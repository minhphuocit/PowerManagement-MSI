//! Only synchronize explicit existing PPM overlay indices. No registry writes,
//! no invention of missing indices (None inherits the base plan). Windows English
//! powercfg format is verified before any writes; other formats fail closed.
use serde::{Serialize,Deserialize};
use std::{os::windows::process::CommandExt,process::Command,path::PathBuf};
use crate::{plan,power::PowerMode};
const MIN:&str="OVERLAY_SCHEME_MIN";
const MAX:&str="OVERLAY_SCHEME_MAX";
const CPU:&str="54533251-82be-4824-96c1-47b60b740d00";
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Entry{pub overlay:String,pub setting:String,pub ac:bool,pub value:u32}
impl Entry{pub fn same_key(&self,b:&Self)->bool{self.overlay==b.overlay&&self.setting==b.setting&&self.ac==b.ac}}
fn allowed(alias:&str)->bool{alias==MIN||alias==MAX}
fn run(args:&[&str])->Result<String,String>{let exe=PathBuf::from(std::env::var_os("SystemRoot").ok_or("SystemRoot unavailable")?).join("System32/powercfg.exe");let out=Command::new(exe).args(args).creation_flags(0x08000000).output().map_err(|e|e.to_string())?;if !out.status.success(){return Err(format!("powercfg {}: {} {}",args.join(" "),out.status,String::from_utf8_lossy(&out.stderr).trim()))}Ok(String::from_utf8_lossy(&out.stdout).into_owned())}
fn parse(alias:&str,out:&str)->Result<Vec<Entry>,String>{
    if !allowed(alias){return Err("Overlay không hợp lệ".into())}
    let mut result=Vec::new();let mut id:Option<String>=None;let mut count=0usize;let mut seen=std::collections::HashSet::new();
    for raw in out.lines(){let line=raw.trim();if let Some(t)=line.strip_prefix("Power Setting GUID:"){let x=t.split_whitespace().next().ok_or("Thiếu GUID overlay")?.to_ascii_lowercase();plan::guid(&x)?;id=Some(x);}
        for (ac,prefix) in [(true,"Current AC Power Setting Index:"),(false,"Current DC Power Setting Index:")]{if let Some(t)=line.strip_prefix(prefix){let setting=id.clone().ok_or("Không xác định GUID overlay")?;if !seen.insert((setting.clone(),ac)){return Err("Overlay trả về giá trị trùng".into())}count+=1;let t=t.trim();if t=="None"{continue}let value=u32::from_str_radix(t.strip_prefix("0x").ok_or("Không đọc được chỉ số overlay")?,16).map_err(|_|"Chỉ số overlay không hợp lệ")?;result.push(Entry{overlay:alias.into(),setting,ac,value});}}
    }
    let expected=if alias==MIN{"961cc777-2547-4f9d-8174-7d86181b8a7a"}else{"ded574b5-45a0-4f42-8737-46345c09c238"};if count==0||seen.iter().any(|(id,ac)|!seen.contains(&(id.clone(),!*ac)))||!out.to_ascii_lowercase().contains(expected){return Err("Không xác minh được output Power Overlay; không thay đổi hệ thống".into())}Ok(result)
}
fn read(alias:&str)->Result<Vec<Entry>,String>{if !allowed(alias){return Err("Overlay không hợp lệ".into())}parse(alias,&run(&["/q",alias,"SUB_PROCESSOR"])?)}
fn write(e:&Entry)->Result<(),String>{if !allowed(&e.overlay)||!plan::SETTINGS.iter().any(|s|s.id==e.setting&&s.subgroup==CPU&&!s.readonly){return Err("Từ chối ghi overlay không xác định".into())}run(&[if e.ac{"/setacvalueindex"}else{"/setdcvalueindex"},&e.overlay,CPU,&e.setting,&e.value.to_string()])?;Ok(())}
pub fn prepare(mode:PowerMode,plan_id:&str)->Result<Vec<(Entry,Entry)>,String>{let alias=match mode{PowerMode::Balanced=>return Ok(Vec::new()),PowerMode::BestPerformance=>MAX,PowerMode::BestPowerEfficiency=>MIN};let g=plan::guid(plan_id)?;let mut result=Vec::new();for old in read(alias)?{let Some(i)=plan::SETTINGS.iter().position(|s|s.id==old.setting&&s.subgroup==CPU&&!s.readonly)else{return Err(format!("Overlay có thiết lập chưa hỗ trợ: {}",old.setting))};let val=plan::read(&g,i,old.ac).ok_or_else(||format!("Không đọc được {} từ Power Plan",plan::SETTINGS[i].label))?;let mut new=old.clone();new.value=val;result.push((old,new));}Ok(result)}
pub fn commit(changes:&[(Entry,Entry)])->Result<(),String>{for (old,new) in changes{if old.value!=new.value{write(new)?;}}Ok(())}
fn verify_entries(entries:&[Entry])->Result<(),String>{for alias in [MIN,MAX]{if !entries.iter().any(|e|e.overlay==alias){continue}let live=read(alias)?;for e in entries.iter().filter(|e|e.overlay==alias){if !live.iter().any(|x|x.same_key(e)&&x.value==e.value){return Err(format!("Overlay chưa xác nhận {} {}",e.setting,if e.ac{"AC"}else{"DC"}))}}}Ok(())}
pub fn verify(changes:&[(Entry,Entry)])->Result<(),String>{verify_entries(&changes.iter().map(|(_,n)|n.clone()).collect::<Vec<_>>())}
pub fn rollback(changes:&[(Entry,Entry)])->Result<(),String>{restore(&changes.iter().filter(|(o,n)|o.value!=n.value).map(|(o,_)|o.clone()).collect::<Vec<_>>())}
pub fn restore(entries:&[Entry])->Result<(),String>{let mut errors=Vec::new();for e in entries.iter().rev(){if let Err(x)=write(e){errors.push(x);}}if let Err(x)=verify_entries(entries){errors.push(x)}if errors.is_empty(){Ok(())}else{Err(errors.join(" | "))}}
#[cfg(test)]mod tests{use super::*;#[test]fn parses_explicit_and_inherited(){let s="Power Scheme GUID: ded574b5-45a0-4f42-8737-46345c09c238\n Power Setting GUID: 75b0ae3f-bce0-45a7-8c89-c9611c25e100 (Maximum processor frequency)\n Current AC Power Setting Index: None\n Current DC Power Setting Index: 0x0000076c\n";let v=parse(MAX,s).unwrap();assert_eq!(v.len(),1);assert!(!v[0].ac);assert_eq!(v[0].value,1900);assert!(parse(MAX,"invalid").is_err());}}
