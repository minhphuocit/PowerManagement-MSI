//! Read-only MSI state detection for the observed Alpha 15 SDK. Registry state is not a setter.
use std::ptr;
use crate::util::to_wide;
#[link(name="advapi32")] extern "system"{fn RegGetValueW(key:*mut core::ffi::c_void,sub:*const u16,value:*const u16,flags:u32,typ:*mut u32,data:*mut core::ffi::c_void,size:*mut u32)->i32;}
fn read(name:&str)->Option<u32>{let key=0x80000002u32 as i32 as isize as *mut core::ffi::c_void;let mut v=0u32;let mut size=4u32;let result=unsafe{RegGetValueW(key,to_wide(r"SOFTWARE\MSI\MSI Center\Component\Base Module\User Scenario").as_ptr(),to_wide(name).as_ptr(),0x00020010,ptr::null_mut(),(&mut v as *mut u32).cast(),&mut size)};if result==0&&size==4{Some(v)}else{None}}
fn decode(mode:u32,smart:u32)->Option<&'static str>{match (mode,smart){(4,0)=>Some("ECO-Silent"),(2,1)|(4,1)=>Some("Smart Auto"),(1,0)=>Some("Extreme Performance"),(2,0)=>Some("Balanced"),_=>None}}
fn current()->Option<&'static str>{decode(read("Mode")?,read("Intelligent")?)}
pub fn status()->String{match (read("Mode"),read("Intelligent")){(Some(m),Some(i))=>match decode(m,i){Some(s)=>format!("MSI: {s}"),None=>format!("MSI: Mode={m}, Intelligent={i}")},_=>"MSI: không đọc được Registry".into()}}
pub fn target_status(target:&str)->String{if target=="Giữ nguyên"||target.is_empty(){return status()}if current()==Some(target){format!("MSI: {target} (đang đúng)")}else{format!("MSI: cần chọn {target} thủ công")}}
#[cfg(test)]mod tests{use super::*;#[test]fn observed_states(){assert_eq!(decode(4,0),Some("ECO-Silent"));assert_eq!(decode(2,1),Some("Smart Auto"));assert_eq!(decode(4,1),Some("Smart Auto"));assert_eq!(decode(1,0),Some("Extreme Performance"));assert_eq!(decode(2,0),Some("Balanced"));assert_eq!(decode(99,0),None);}}


// Fixed User Scenario requests verified on Alpha 15 via the local MSI SDK.
// No direct registry/EC writes. Smart Auto activation has not been verified.
fn sdk_dword(path: &str, name: &str) -> Option<u32> {
    let key = 0x80000002u32 as i32 as isize as *mut core::ffi::c_void;
    let mut value = 0u32;
    let mut size = 4u32;
    let rc = unsafe {
        RegGetValueW(key, to_wide(path).as_ptr(), to_wide(name).as_ptr(),
            0x00020010, ptr::null_mut(), (&mut value as *mut u32).cast(), &mut size)
    };
    if rc == 0 && size == 4 { Some(value) } else { None }
}

fn sdk_send(payload: &[u8], ack: bool) -> Result<Vec<u8>, String> {
    use std::io::{Read, Write};
    use std::net::{Ipv4Addr, SocketAddr, TcpStream};
    use std::time::Duration;
    let id = sdk_dword(r"SOFTWARE\MSI\MSI Center\Component\Base Module", "ID")
        .filter(|v| *v != 0).ok_or("MSI: không đọc được ID Base Module")?;
    let port = sdk_dword(r"SOFTWARE\MSI\MSI Center\Component\SDK", "Server Port")
        .and_then(|v| u16::try_from(v).ok()).filter(|v| *v != 0)
        .ok_or("MSI: không đọc được cổng SDK")?;
    let timeout = Duration::from_secs(3);
    let mut stream = TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, port)), timeout)
        .map_err(|e| format!("MSI SDK: {e}"))?;
    stream.set_read_timeout(Some(timeout)).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(timeout)).map_err(|e| e.to_string())?;
    let mut packet = id.to_le_bytes().to_vec();
    packet.extend_from_slice(payload);
    stream.write_all(&packet).map_err(|e| format!("MSI SDK gửi: {e}"))?;
    if ack {
        let mut b = [0u8; 1];
        stream.read_exact(&mut b).map_err(|e| format!("MSI SDK phản hồi: {e}"))?;
        if b[0] != b'1' { return Err("MSI SDK từ chối yêu cầu".into()); }
        return Ok(b.to_vec());
    }
    let mut bytes = Vec::new();
    let mut buf = [0u8; 1024];
    let started = std::time::Instant::now();
    loop {
        let left = timeout.saturating_sub(started.elapsed());
        if left.is_zero() { return Err("MSI SDK hết thời gian đọc".into()); }
        stream.set_read_timeout(Some(left)).map_err(|e| e.to_string())?;
        let n = stream.read(&mut buf).map_err(|e| format!("MSI SDK đọc: {e}"))?;
        if n == 0 { break; }
        bytes.extend_from_slice(&buf[..n]);
        if bytes.len() > 8192 { return Err("MSI SDK trả dữ liệu quá lớn".into()); }
        if serde_json::from_slice::<serde_json::Value>(&bytes).is_ok() { return Ok(bytes); }
    }
    Err("MSI SDK không trả JSON hợp lệ".into())
}

fn sdk_scenario() -> Result<serde_json::Value, String> {
    let value: serde_json::Value = serde_json::from_slice(&sdk_send(&[0, 5], false)?)
        .map_err(|e| format!("MSI JSON: {e}"))?;
    if !value.is_object() || ["Index", "Performance", "Fan", "KB", "PB"]
        .iter().any(|k| value.get(*k).and_then(|v| v.as_i64()).is_none())
        || value.get("IsLoad").and_then(|v| v.as_bool()).is_none() {
        return Err("MSI SDK: cấu trúc Scenario không đúng mẫu đã kiểm thử".into());
    }
    Ok(value)
}

fn fixed_index(target: &str) -> Option<u32> {
    match target { "ECO-Silent" => Some(4), "Balanced" => Some(2),
        "Extreme Performance" => Some(1), _ => None }
}

pub fn apply_target(target: &str) -> Result<String, String> {
    if target.is_empty() || target == "Giữ nguyên" { return Ok(status()); }
    if target == "Smart Auto" {
        return if current() == Some(target) { Ok("MSI: Smart Auto đang bật".into()) }
            else { Err("MSI: Smart Auto cần chọn thủ công (chưa xác minh lệnh bật)".into()) };
    }
    let index = fixed_index(target).ok_or("MSI: chế độ chưa hỗ trợ")?;
    let mode = read("Mode").ok_or("MSI: không đọc được Mode")?;
    let intelligent = read("Intelligent").ok_or("MSI: không đọc được Intelligent")?;
    if decode(mode, intelligent).is_none() { return Err("MSI: trạng thái hiện tại chưa xác định, không gửi lệnh".into()); }
    let mut value = sdk_scenario()?;
    if value["Index"].as_u64() != Some(u64::from(mode)) {
        return Err("MSI: SDK và Registry chưa đồng nhất, không gửi lệnh".into());
    }
    if mode == index && intelligent == 0 { return Ok(format!("MSI: {target} (đang đúng)")); }
    value["Index"] = serde_json::Value::from(index);
    let json = serde_json::to_vec(&value).map_err(|e| e.to_string())?;
    let mut payload = vec![0, 18];
    payload.extend_from_slice(&json);
    sdk_send(&payload, true)?;
    std::thread::sleep(std::time::Duration::from_secs(2));
    let live = sdk_scenario()?;
    if live["Index"].as_u64() != Some(u64::from(index)) || current() != Some(target) {
        return Err(format!("MSI chưa xác nhận {target}; {}. Kiểm tra MSI Center.", status()));
    }
    Ok(format!("MSI: {target} (SDK xác nhận)"))
}

#[cfg(test)]
#[test]
fn fixed_scenario_indices() {
    assert_eq!(fixed_index("ECO-Silent"), Some(4));
    assert_eq!(fixed_index("Balanced"), Some(2));
    assert_eq!(fixed_index("Extreme Performance"), Some(1));
    assert_eq!(fixed_index("Smart Auto"), None);
}
