//! Read-only MSI state detection for the observed Alpha 15 SDK. Registry state is not a setter.
use std::ptr;
use crate::util::to_wide;
#[link(name="advapi32")] extern "system"{fn RegGetValueW(key:*mut core::ffi::c_void,sub:*const u16,value:*const u16,flags:u32,typ:*mut u32,data:*mut core::ffi::c_void,size:*mut u32)->i32;}
fn read(name:&str)->Option<u32>{let key=0x80000002u32 as i32 as isize as *mut core::ffi::c_void;let mut v=0u32;let mut size=4u32;let result=unsafe{RegGetValueW(key,to_wide(r"SOFTWARE\MSI\MSI Center\Component\Base Module\User Scenario").as_ptr(),to_wide(name).as_ptr(),0x00020010,ptr::null_mut(),(&mut v as *mut u32).cast(),&mut size)};if result==0&&size==4{Some(v)}else{None}}
fn decode(mode:u32,smart:u32)->Option<&'static str>{
    match (mode,smart){
        (4,0)=>Some("ECO-Silent"),
        (2,1)|(4,1)=>Some("Smart Auto"),
        (1,0)=>Some("Extreme Performance"),
        (2,0)=>Some("Balanced"),
        _=>None
    }
}
fn current()->Option<&'static str>{decode(read("Mode")?,read("Intelligent")?)}
pub fn status()->String{match (read("Mode"),read("Intelligent")){(Some(m),Some(i))=>match decode(m,i){Some(s)=>format!("MSI: {s}"),None=>format!("MSI: Mode={m}, Intelligent={i}")},_=>"MSI: Registry read failed".into()}}
pub fn target_status(target:&str)->String{if current()==Some(target){format!("MSI: {target} (đang đúng)")}else{format!("MSI: cần chọn {target} thủ công")}}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observed_states() {
        assert_eq!(decode(4,0),Some("ECO-Silent"));
        assert_eq!(decode(2,1),Some("Smart Auto"));
        assert_eq!(decode(4,1),Some("Smart Auto"));
        assert_eq!(decode(1,0),Some("Extreme Performance"));
        assert_eq!(decode(2,0),Some("Balanced"));
        assert_eq!(decode(99,0),None);
    }
}
