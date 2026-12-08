//! Read and write only an explicit list of power settings via documented Power APIs.
use std::{ptr,ffi::c_void};
use windows_sys::core::GUID;
use crate::config::{Pair,Profile};
#[link(name="powrprof")]
extern "system" {
    fn PowerGetActiveScheme(root:*mut c_void,out:*mut *mut GUID)->u32;
    fn PowerSetActiveScheme(root:*mut c_void,scheme:*const GUID)->u32;
    fn PowerReadACValueIndex(root:*mut c_void,scheme:*const GUID,sub:*const GUID,set:*const GUID,out:*mut u32)->u32;
    fn PowerReadDCValueIndex(root:*mut c_void,scheme:*const GUID,sub:*const GUID,set:*const GUID,out:*mut u32)->u32;
    fn PowerWriteACValueIndex(root:*mut c_void,scheme:*const GUID,sub:*const GUID,set:*const GUID,val:u32)->u32;
    fn PowerWriteDCValueIndex(root:*mut c_void,scheme:*const GUID,sub:*const GUID,set:*const GUID,val:u32)->u32;
}
#[link(name="kernel32")]
extern "system" {fn LocalFree(mem:*mut c_void)->*mut c_void;}
const CPU:&str="54533251-82be-4824-96c1-47b60b740d00";
const WIFI:&str="19cbb8fa-5279-450e-9fac-8a3d5fedd0c1";
const PCIE:&str="501a4d13-42af-4429-9fd1-a8218c268e20";
pub struct Setting {pub label:&'static str,pub subgroup:&'static str,pub id:&'static str,pub max:u32}
pub const SETTINGS:[Setting;10]=[
    Setting{label:"CPU max frequency (MHz; 0 = unlimited)",subgroup:CPU,id:"75b0ae3f-bce0-45a7-8c89-c9611c25e100",max:10000},
    Setting{label:"CPU minimum state (%)",subgroup:CPU,id:"893dee8e-2bef-41e0-89c6-b55d0929964c",max:100},
    Setting{label:"CPU maximum state (%)",subgroup:CPU,id:"bc5038f7-23e0-4960-96da-33abaf5935ec",max:100},
    Setting{label:"Boost mode (0 off, 1 on, 2-6)",subgroup:CPU,id:"be337238-0d82-4146-a960-4f3749d470c7",max:6},
    Setting{label:"Energy preference EPP (%)",subgroup:CPU,id:"36687f9e-e3a5-4dbf-b1dc-15eb381c6863",max:100},
    Setting{label:"Cooling (0 passive, 1 active)",subgroup:CPU,id:"94d3a615-a899-4ac5-ae2b-e4d8f634367f",max:1},
    Setting{label:"Increase threshold (%)",subgroup:CPU,id:"06cadf0e-64ed-448a-8927-ce7bf90eb35d",max:100},
    Setting{label:"Decrease threshold (%)",subgroup:CPU,id:"12a0ab44-fe28-4fa9-b3bd-4b64f44960a6",max:100},
    Setting{label:"Wi-Fi saving (0 performance - 3 max saving)",subgroup:WIFI,id:"12bbebe6-58d6-4636-95bb-3217ef867c1a",max:3},
    Setting{label:"PCIe saving (0 off, 1 moderate, 2 max)",subgroup:PCIE,id:"ee12f906-d277-404b-b6da-e5fa1a576df5",max:2},
];
fn guid(s:&str)->Result<GUID,String>{ let h=s.replace('-',""); if h.len()!=32 || !h.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid GUID".into())} let v=|a,b|u32::from_str_radix(&h[a..b],16).unwrap(); let mut data4=[0;8]; for (i,x) in data4.iter_mut().enumerate(){*x=v(16+i*2,18+i*2) as u8;} Ok(GUID{data1:v(0,8),data2:v(8,12) as u16,data3:v(12,16) as u16,data4}) }
fn text(g:&GUID)->String{format!("{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",g.data1,g.data2,g.data3,g.data4[0],g.data4[1],g.data4[2],g.data4[3],g.data4[4],g.data4[5],g.data4[6],g.data4[7])}
pub fn active()->Result<String,String>{unsafe{let mut p=ptr::null_mut();let r=PowerGetActiveScheme(ptr::null_mut(),&mut p);if r!=0||p.is_null(){return Err(format!("PowerGetActiveScheme: {r}"))}let s=text(&*p);LocalFree(p.cast());Ok(s)}}
fn read(g:&GUID,i:usize,ac:bool)->Option<u32>{let s=&SETTINGS[i];let a=guid(s.subgroup).ok()?;let b=guid(s.id).ok()?;let mut v=0;let r=unsafe{if ac{PowerReadACValueIndex(ptr::null_mut(),g,&a,&b,&mut v)}else{PowerReadDCValueIndex(ptr::null_mut(),g,&a,&b,&mut v)}};if r==0{Some(v)}else{None}}
fn write(g:&GUID,i:usize,ac:bool,v:u32)->Result<(),String>{let s=&SETTINGS[i];let a=guid(s.subgroup)?;let b=guid(s.id)?;let r=unsafe{if ac{PowerWriteACValueIndex(ptr::null_mut(),g,&a,&b,v)}else{PowerWriteDCValueIndex(ptr::null_mut(),g,&a,&b,v)}};if r==0{Ok(())}else{Err(format!("{} {}: error {r}",s.label,if ac{"AC"}else{"DC"}))}}
pub fn capture(p:&mut Profile)->Result<(),String>{let id=active()?;let g=guid(&id)?;p.plan=Some(id);p.cpu=(0..SETTINGS.len()).map(|i|Pair{ac:read(&g,i,true),dc:read(&g,i,false)}).collect();Ok(())}
pub fn validate(p:&Profile)->Result<(),String>{if p.cpu.len()>SETTINGS.len(){return Err("Too many power settings".into())}for (i,v) in p.cpu.iter().enumerate(){for n in [v.ac,v.dc].into_iter().flatten(){if n>SETTINGS[i].max || (i==2 && n==0) || (i==0 && n>0 && n<400){return Err(format!("Invalid value for {}",SETTINGS[i].label))}}}for ac in [true,false]{let get=|i:usize|p.cpu.get(i).and_then(|v|if ac{v.ac}else{v.dc});if let (Some(a),Some(b))=(get(1),get(2)){if a>b{return Err("CPU minimum exceeds maximum".into())}}}Ok(())}
/// All writes are preflighted. On write or activation failure, restore changed values.
pub fn apply(p:&Profile)->Result<(),String>{validate(p)?;if !p.cpu.iter().any(|v|v.ac.is_some()||v.dc.is_some()){return Ok(())}let id=active()?;if p.plan.as_deref()!=Some(id.as_str()){return Err("Active Power Plan changed; capture/save this profile against the current plan first".into())}let g=guid(&id)?;let mut changes=Vec::new();for (i,pair) in p.cpu.iter().enumerate(){for (ac,v) in [(true,pair.ac),(false,pair.dc)]{if let Some(v)=v{let old=read(&g,i,ac).ok_or_else(||format!("Unsupported: {}",SETTINGS[i].label))?;if old!=v{changes.push((i,ac,old,v));}}}}
// Validate minimum/maximum against unchanged counterpart as well.
for ac in [true,false]{let effective=|i:usize|p.cpu.get(i).and_then(|x|if ac{x.ac}else{x.dc}).or_else(||read(&g,i,ac));if let (Some(a),Some(b))=(effective(1),effective(2)){if a>b{return Err("CPU minimum exceeds maximum".into())}}}
if changes.is_empty(){return Ok(())}let mut done=Vec::new();let result=(||{for &(i,ac,old,v) in &changes{write(&g,i,ac,v)?;done.push((i,ac,old));}if active()?!=id{return Err("Active plan changed during apply".into())}let r=unsafe{PowerSetActiveScheme(ptr::null_mut(),&g)};if r!=0{return Err(format!("Plan activation: {r}"))}for &(i,ac,_,v) in &changes{if read(&g,i,ac)!=Some(v){return Err(format!("Readback mismatch: {}",SETTINGS[i].label))}}Ok(())})();if let Err(e)=result{let mut failed=false;for (i,ac,old) in done.into_iter().rev(){failed|=write(&g,i,ac,old).is_err();}if active().ok().as_deref()==Some(id.as_str()){failed|=unsafe{PowerSetActiveScheme(ptr::null_mut(),&g)}!=0;}return Err(format!("{e}; rollback {}",if failed{"incomplete"}else{"attempted successfully"}))}Ok(())}
#[cfg(test)] mod tests{use super::*;#[test]fn reject_unsafe_values(){let mut p=Profile::default();p.cpu=vec![Pair{ac:Some(1),dc:None}];assert!(validate(&p).is_err());p.cpu=vec![Pair{ac:Some(3300),dc:Some(2000)},Pair{ac:Some(90),dc:None},Pair{ac:Some(10),dc:None}];assert!(validate(&p).is_err());}#[test]fn guid_roundtrip(){assert_eq!(text(&guid(CPU).unwrap()),CPU);}}
