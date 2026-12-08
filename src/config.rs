use serde::{Deserialize,Serialize};
use std::{fs,path::PathBuf};
use crate::power::PowerMode;
#[derive(Clone,Debug,Serialize,Deserialize,Default,PartialEq,Eq)]
#[serde(default)]
pub struct Pair { pub ac: Option<u32>, pub dc: Option<u32> }
#[derive(Clone,Debug,Serialize,Deserialize,Default,PartialEq,Eq)]
#[serde(default)]
pub struct Screen { pub id:String, pub name:String, pub hz:u32 }
#[derive(Clone,Debug,Serialize,Deserialize,Default,PartialEq,Eq)]
#[serde(default)]
pub struct Profile {
    pub plan: Option<String>,
    pub cpu: Vec<Pair>,
    pub screens: Vec<Screen>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(default)]
pub struct Config { pub schema:u32, pub managed:[Option<String>;3], pub verified_modes:[bool;3], pub v21_original:Option<Profile>, pub v21_mode:Option<u32>, pub overlay_original:Vec<crate::overlay::Entry>, pub last_report:String, pub approved_screens:[Vec<Screen>;3], pub profiles: [Profile;3], pub last:Option<u32>, pub restore_on_login:bool, pub original:Option<Profile>, pub original_mode:Option<u32> }
impl Default for Config {
    fn default()->Self {
        let p=[Profile::default(),Profile::default(),Profile::default()];
        Self { schema:0,managed:[None,None,None],verified_modes:[false;3],v21_original:None,v21_mode:None,overlay_original:vec![],last_report:String::new(),approved_screens:[vec![],vec![],vec![]],profiles:p,last:None,restore_on_login:true,original:None,original_mode:None }
    }
}
pub fn path()->Result<PathBuf,String>{ Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA unavailable")?).join("PowerProfile").join("profiles.json")) }
pub fn load()->Result<Config,String>{ let p=path()?; if !p.exists(){return Ok(Config::default())} {let mut c:Config=serde_json::from_slice(&fs::read(p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;if c.schema<2{c.schema=2;c.restore_on_login=true;}if c.schema<3{c.approved_screens=[vec![],vec![],vec![]];}Ok(c)} }
pub fn save(c:&Config)->Result<(),String>{ let mut c=c.clone();c.schema=5;let p=path()?; fs::create_dir_all(p.parent().unwrap()).map_err(|e|e.to_string())?; let backup=p.with_file_name("profiles-before-final.json");if p.exists()&&!backup.exists(){let old:serde_json::Value=serde_json::from_slice(&fs::read(&p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;if old.get("schema").and_then(|v|v.as_u64()).unwrap_or(0)<4{fs::copy(&p,&backup).map_err(|e|e.to_string())?;}}let clean_backup=p.with_file_name("profiles-before-v101.json");if p.exists()&&!clean_backup.exists(){let old:serde_json::Value=serde_json::from_slice(&fs::read(&p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;if old.get("schema").and_then(|v|v.as_u64()).unwrap_or(0)<5{fs::copy(&p,&clean_backup).map_err(|e|e.to_string())?;}}let tmp=p.with_extension("tmp"); fs::write(&tmp,serde_json::to_vec_pretty(&c).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?; fs::rename(tmp,p).map_err(|e|e.to_string()) }
pub fn index(m:PowerMode)->usize{ m.to_stored_u32() as usize }
#[cfg(test)] mod tests {use super::*;#[test]fn defaults_do_not_apply_hardware(){let c=Config::default();assert!(c.restore_on_login);assert!(c.profiles.iter().all(|p|p.cpu.is_empty()&&p.screens.is_empty()));}#[test]fn config_roundtrip(){let c=Config::default();let d:Config=serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();assert!(d.profiles[2].cpu.is_empty());assert!(d.restore_on_login);}}

#[cfg(test)] mod final_tests {use super::*;#[test]fn legacy_config(){let c:Config=serde_json::from_str(r#"{"schema":3,"profiles":[{"msi_label":"Smart Auto"},{},{"screens":[{"id":"abc","name":"screen","hz":60}]}]}"#).unwrap();assert_eq!(c.profiles[2].screens[0].hz,60);assert!(!serde_json::to_string(&c).unwrap().contains("msi_label"));}}

pub fn active_profile()->Option<PowerMode>{let id=crate::plan::active().ok()?;let c=load().ok()?;c.managed.iter().position(|x|x.as_deref()==Some(id.as_str())).and_then(|i|PowerMode::from_stored_u32(i as u32))}
