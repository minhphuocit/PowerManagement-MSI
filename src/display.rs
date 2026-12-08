//! Change only driver-enumerated refresh modes for active extended displays.
use std::{ptr,collections::BTreeSet};
use windows_sys::Win32::Graphics::Gdi::*;
use crate::{config::Screen,util::to_wide};
#[derive(Clone,Debug)]
pub struct Display {pub id:String,pub name:String,pub title:String,pub hz:u32,pub rates:Vec<u32>}
fn strw(a:&[u16])->String{String::from_utf16_lossy(&a[..a.iter().position(|&x|x==0).unwrap_or(a.len())])}
fn current(name:&str)->Option<DEVMODEW>{let mut d:DEVMODEW=unsafe{std::mem::zeroed()};d.dmSize=std::mem::size_of::<DEVMODEW>() as u16;if unsafe{EnumDisplaySettingsW(to_wide(name).as_ptr(),ENUM_CURRENT_SETTINGS,&mut d)}==0{None}else{Some(d)}}
pub fn enumerate()->Vec<Display>{let mut out=Vec::new();for i in 0..32{let mut d:DISPLAY_DEVICEW=unsafe{std::mem::zeroed()};d.cb=std::mem::size_of::<DISPLAY_DEVICEW>() as u32;if unsafe{EnumDisplayDevicesW(ptr::null(),i,&mut d,0)}==0{break}if d.StateFlags&DISPLAY_DEVICE_ATTACHED_TO_DESKTOP==0 || d.StateFlags&DISPLAY_DEVICE_MIRRORING_DRIVER!=0{continue}let name=strw(&d.DeviceName);let Some(c)=current(&name) else{continue};let mut m:DISPLAY_DEVICEW=unsafe{std::mem::zeroed()};m.cb=std::mem::size_of::<DISPLAY_DEVICEW>() as u32;if unsafe{EnumDisplayDevicesW(d.DeviceName.as_ptr(),0,&mut m,1)}==0{continue}let id=strw(&m.DeviceID);if id.is_empty(){continue}let mut rates=BTreeSet::new();for n in 0..4096{let mut v:DEVMODEW=unsafe{std::mem::zeroed()};v.dmSize=std::mem::size_of::<DEVMODEW>() as u16;if unsafe{EnumDisplaySettingsW(d.DeviceName.as_ptr(),n,&mut v)}==0{break}if v.dmPelsWidth==c.dmPelsWidth&&v.dmPelsHeight==c.dmPelsHeight&&v.dmBitsPerPel==c.dmBitsPerPel&&(unsafe{v.Anonymous2.dmDisplayFlags==c.Anonymous2.dmDisplayFlags})&&v.dmDisplayFrequency>1{rates.insert(v.dmDisplayFrequency);}}out.push(Display{id,name,title:strw(&m.DeviceString),hz:c.dmDisplayFrequency,rates:rates.into_iter().collect()});}out}
pub fn capture()->Vec<Screen>{enumerate().into_iter().map(|d|Screen{id:d.id,name:d.name,hz:d.hz}).collect()}
fn set(name:&str,hz:u32,flags:u32)->Result<(),String>{let mut d=current(name).ok_or("Display disappeared")?;d.dmFields=DM_DISPLAYFREQUENCY;d.dmDisplayFrequency=hz;let r=unsafe{ChangeDisplaySettingsExW(to_wide(name).as_ptr(),&d,ptr::null_mut(),flags,ptr::null())};if r==DISP_CHANGE_SUCCESSFUL{Ok(())}else{Err(format!("{name} {hz} Hz: display driver code {r}"))}}
/// Test every requested rate first, then apply only driver-enumerated modes.
/// No modal dialog; verify current settings and revert on a reported failure.
pub fn apply(screens:&[Screen])->Result<String,String>{
    let live=enumerate();let mut changes=Vec::<(String,u32,u32)>::new();let mut missing=0;
    for s in screens{
        let Some(d)=live.iter().find(|d|d.id==s.id)else{missing+=1;continue};
        if d.hz==s.hz{continue}
        if !d.rates.contains(&s.hz){return Err(format!("{}: {} Hz không được hỗ trợ ở độ phân giải hiện tại",d.name,s.hz))}
        if changes.iter().any(|(name,_,_)|name==&d.name){return Err("Màn hình trùng lặp".into())}
        set(&d.name,s.hz,CDS_TEST)?;changes.push((d.name.clone(),d.hz,s.hz));
    }
    let mut done=Vec::<(String,u32)>::new();
    for (name,old,new) in &changes{
        done.push((name.clone(),*old));
        let result=set(name,*new,0).and_then(|_|if current(name).map(|d|d.dmDisplayFrequency)==Some(*new){Ok(())}else{Err(format!("{name}: driver chưa xác nhận {new} Hz"))});
        if let Err(e)=result{let mut failed=false;for (n,o) in done.iter().rev(){failed|=set(n,*o,0).is_err();}return Err(format!("{e}; hoàn tác {}",if failed{"chưa đầy đủ"}else{"OK"}));}
    }
    Ok(format!("Màn hình: {} đã đổi, {} chưa kết nối",changes.len(),missing))
}
