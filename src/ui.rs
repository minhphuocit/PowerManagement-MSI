//! Native Win32 settings UI; no browser runtime or additional resident processes.
use std::{cell::RefCell,ptr};
use windows_sys::Win32::{Foundation::{HWND,LPARAM,WPARAM},System::LibraryLoader::GetModuleHandleW,UI::WindowsAndMessaging::*};
use crate::{config::{self,Config,Pair,Profile,Screen},display,plan,power::{self,PowerMode},util::to_wide};
pub const EDIT_ECO:u32=3001;pub const EDIT_BAL:u32=3002;pub const EDIT_PERF:u32=3003;
const CAPTURE:u32=3010; const SAVE:u32=3011; const RESTORE:u32=3013; const STARTUP:u32=3016; const OPEN_PLAN:u32=3017; const STATUS:u32=3018; const TITLE:u32=3019; const MON_LABEL:u32=3030; const MON_HZ:u32=3040; const GROUP:u32=3050; const PREV:u32=3051; const NEXT:u32=3052; const PAGE:u32=3053; const HEADER:u32=3054; const SECTION_POWER:u32=3055; const SECTION_DISPLAY:u32=3056; const LIVE:u32=3057; const ENERGY:u32=3058; const ROW_LABEL:u32=3100; const EDIT_BASE:u32=3200; const COMBO_BASE:u32=3300; const ROWS:usize=10;
struct State {mode:PowerMode,draft:Profile,initial:Profile,displays:Vec<display::Display>,created:bool,group:usize,page:usize}
thread_local!{static UI:RefCell<State>=RefCell::new(State{mode:PowerMode::Balanced,draft:Profile::default(),initial:Profile::default(),displays:vec![],created:false,group:0,page:0});}
fn groups()->Vec<&'static str>{let mut v=vec!["Thông dụng (10 mục)","Tất cả (169 mục)"];for s in &plan::SETTINGS{if !v.contains(&s.group){v.push(s.group);}}v}
fn indices(group:usize)->Vec<usize>{let gs=groups();match group{0=>(0..10).collect(),1=>(0..plan::SETTINGS.len()).collect(),n=>plan::SETTINGS.iter().enumerate().filter(|(_,s)|gs.get(n)==Some(&s.group)).map(|(i,_)|i).collect()}}
fn visible(group:usize,page:usize)->Vec<usize>{indices(group).into_iter().skip(page*ROWS).take(ROWS).collect()}
fn child(parent:HWND,class:&str,label:&str,x:i32,y:i32,w:i32,h:i32,id:u32,style:u32)->HWND{unsafe{let handle=CreateWindowExW(if class=="EDIT"{WS_EX_CLIENTEDGE}else{0},to_wide(class).as_ptr(),to_wide(label).as_ptr(),WS_CHILD|WS_VISIBLE|style,x,y,w,h,parent,id as usize as HMENU,GetModuleHandleW(ptr::null()),ptr::null());SendMessageW(handle,WM_SETFONT,font() as WPARAM,1);handle}}
use windows_sys::Win32::Graphics::Gdi::*;
use std::sync::OnceLock;
fn font()->HFONT{static FONT:OnceLock<usize>=OnceLock::new();*FONT.get_or_init(||unsafe{let f=CreateFontW(-16,0,0,0,400,0,0,0,1,0,0,5,0,to_wide("Segoe UI").as_ptr());if f.is_null(){GetStockObject(DEFAULT_GUI_FONT) as usize}else{f as usize}}) as HFONT}
fn brush(rgb:u32)->HBRUSH{static BG:OnceLock<usize>=OnceLock::new();static BLUE:OnceLock<usize>=OnceLock::new();static ROW:OnceLock<usize>=OnceLock::new();static GREEN:OnceLock<usize>=OnceLock::new();let slot=match rgb{0x00553b18=>&BLUE,0x00ffffff=>&ROW,0x00e0f2e5=>&GREEN,_=>&BG};*slot.get_or_init(||unsafe{CreateSolidBrush(rgb) as usize}) as HBRUSH}
pub fn color_static(w:WPARAM,l:LPARAM)->isize{unsafe{let dc=w as HDC;let id=GetDlgCtrlID(l as HWND) as u32;let (bg,fg)=if matches!(id,HEADER|SECTION_POWER|SECTION_DISPLAY){(0x00553b18,0x00ffffff)}else if id==LIVE||id==ENERGY{(0x00e0f2e5,0x00395c24)}else if id>=ROW_LABEL&&id<ROW_LABEL+ROWS as u32&&id%2==0{(0x00ffffff,0x00352c20)}else{(0x00f6f4f1,0x00352c20)};SetBkColor(dc,bg);SetTextColor(dc,fg);brush(bg) as isize}}
pub fn erase(h:HWND,w:WPARAM)->isize{unsafe{let mut r=std::mem::zeroed();GetClientRect(h,&mut r);FillRect(w as HDC,&r,brush(0x00f6f4f1));}1}
#[link(name="dwmapi")] extern "system"{fn DwmSetWindowAttribute(h:HWND,a:u32,v:*const core::ffi::c_void,n:u32)->i32;}
fn decorate(h:HWND){unsafe{let round:u32=2;let border:u32=0x00d4c7b8;let _=DwmSetWindowAttribute(h,33,(&round as *const u32).cast(),4);let _=DwmSetWindowAttribute(h,34,(&border as *const u32).cast(),4);}}
#[link(name="user32")] extern "system"{#[link_name="EnableWindow"] fn enable_window(h:HWND,on:i32)->i32;}
fn enable(h:HWND,id:u32,on:bool){unsafe{enable_window(ctrl(h,id),on as i32);}}
fn show_ctrl(h:HWND,id:u32,on:bool){unsafe{ShowWindow(ctrl(h,id),if on{SW_SHOW}else{SW_HIDE});}}
fn static_label(h:HWND,t:&str,x:i32,y:i32,w:i32,id:u32){child(h,"STATIC",t,x,y,w,22,id,0);}
fn button(h:HWND,t:&str,x:i32,y:i32,w:i32,id:u32){child(h,"BUTTON",t,x,y,w,29,id,WS_TABSTOP|BS_PUSHBUTTON as u32);}
fn ctrl(h:HWND,id:u32)->HWND{unsafe{GetDlgItem(h,id as i32)}}
fn text(h:HWND,id:u32,t:&str){unsafe{SetWindowTextW(ctrl(h,id),to_wide(t).as_ptr());}}
fn read(h:HWND,id:u32)->String{unsafe{let c=ctrl(h,id);let mut buf=[0u16;256];let n=GetWindowTextW(c,buf.as_mut_ptr(),buf.len() as i32);String::from_utf16_lossy(&buf[..n.max(0) as usize])}}
fn send(h:HWND,id:u32,msg:u32,w:WPARAM,l:LPARAM)->isize{unsafe{SendMessageW(ctrl(h,id),msg,w,l)}}
fn check(h:HWND,id:u32,b:bool){send(h,id,BM_SETCHECK,if b{1}else{0},0);}
fn checked(h:HWND,id:u32)->bool{send(h,id,BM_GETCHECK,0,0)==1}
fn combo(h:HWND,id:u32,values:&[String],selected:usize){send(h,id,CB_RESETCONTENT,0,0);for v in values{send(h,id,CB_ADDSTRING,0,to_wide(v).as_ptr() as LPARAM);}send(h,id,CB_SETCURSEL,selected,0);}
fn sel(h:HWND,id:u32)->usize{send(h,id,CB_GETCURSEL,0,0).max(0) as usize}
fn notice(h:HWND,t:&str){unsafe{MessageBoxW(h,to_wide(t).as_ptr(),to_wide("PowerProfile").as_ptr(),MB_OK|MB_ICONINFORMATION);}}
fn ask(h:HWND,t:&str)->bool{unsafe{MessageBoxW(h,to_wide(t).as_ptr(),to_wide("PowerProfile").as_ptr(),MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2)==IDYES}}
fn status(h:HWND,t:&str){text(h,STATUS,t);}
fn create(h:HWND){
    decorate(h);
    static_label(h,"   POWERPROFILE  /  Quản lý điện năng  ·  1.0",20,12,740,HEADER);
    for (x,id,label) in [(20,EDIT_ECO,"Tiết kiệm điện"),(270,EDIT_BAL,"Cân bằng"),(520,EDIT_PERF,"Hiệu năng cao")]{child(h,"BUTTON",label,x,44,240,29,id,WS_TABSTOP|BS_OWNERDRAW as u32);}
    static_label(h,"",20,81,740,TITLE);
    static_label(h,"",20,105,740,LIVE);
    static_label(h,"   01  /  THIẾT LẬP POWER PLAN",20,136,740,SECTION_POWER);
    child(h,"COMBOBOX","",20,166,350,300,GROUP,WS_TABSTOP|WS_VSCROLL|CBS_DROPDOWNLIST as u32);
    combo(h,GROUP,&groups().iter().map(|x|x.to_string()).collect::<Vec<_>>(),0);
    button(h,"‹ Trước",380,164,85,PREV);button(h,"Sau ›",474,164,85,NEXT);static_label(h,"",575,169,185,PAGE);
    static_label(h,"Thông số (trống = giữ nguyên)",20,201,398,0);static_label(h,"Cắm sạc",432,201,155,0);static_label(h,"Dùng pin",600,201,160,0);
    for i in 0..ROWS{let y=228+i as i32*27;static_label(h,"",24,y+3,400,ROW_LABEL+i as u32);for (j,x) in [(0u32,432),(1,600)]{let id=i as u32*2+j;child(h,"EDIT","",x,y,160,25,EDIT_BASE+id,WS_TABSTOP|ES_NUMBER as u32|ES_AUTOHSCROLL as u32);child(h,"COMBOBOX","",x,y,160,250,COMBO_BASE+id,WS_TABSTOP|WS_VSCROLL|CBS_DROPDOWNLIST as u32);}}
    static_label(h,"   02  /  MÀN HÌNH  ·  Tần số quét",20,508,740,SECTION_DISPLAY);
    for i in 0..2{let y=536+i as i32*29;static_label(h,"",24,y+3,400,MON_LABEL+i);child(h,"COMBOBOX","",432,y,328,180,MON_HZ+i,WS_TABSTOP|WS_VSCROLL|CBS_DROPDOWNLIST as u32);}
    static_label(h,"",20,599,740,ENERGY);
    child(h,"BUTTON","Đăng nhập: tự áp dụng Tiết kiệm điện một lần sau 15 giây",24,627,735,25,STARTUP,WS_TABSTOP|BS_AUTOCHECKBOX as u32);
    button(h,"Đọc Power Plan",20,660,176,CAPTURE);button(h,"Power Options",208,660,176,OPEN_PLAN);button(h,"Lưu profile",396,660,176,SAVE);button(h,"Khôi phục nguồn gốc",584,660,176,RESTORE);
    child(h,"STATIC","",20,698,740,52,STATUS,0);
}
fn fill_rows(h:HWND){UI.with(|u|{let s=u.borrow();let list=visible(s.group,s.page);let total=indices(s.group).len().div_ceil(ROWS).max(1);text(h,PAGE,&format!("Trang {} / {}",s.page+1,total));enable(h,PREV,s.page>0);enable(h,NEXT,s.page+1<total);for row in 0..ROWS{let rid=ROW_LABEL+row as u32;let item=list.get(row).copied();text(h,rid,item.map(|i|plan::SETTINGS[i].label).unwrap_or(""));for (j,ac) in [(0,true),(1,false)]{let id=row as u32*2+j;let edit=EDIT_BASE+id;let cb=COMBO_BASE+id;let Some(i)=item else{show_ctrl(h,edit,false);show_ctrl(h,cb,false);continue};let setting=&plan::SETTINGS[i];let pair=s.draft.cpu.get(i).cloned().unwrap_or_default();let v=if setting.readonly{plan::active().ok().and_then(|a|plan::guid(&a).ok()).and_then(|g|plan::read(&g,i,ac))}else if ac{pair.ac}else{pair.dc};if setting.choices.is_empty(){show_ctrl(h,cb,false);show_ctrl(h,edit,true);enable(h,edit,!setting.readonly);text(h,edit,&v.map(|n|n.to_string()).unwrap_or_default());}else{show_ctrl(h,edit,false);show_ctrl(h,cb,true);enable(h,cb,!setting.readonly);let mut items=vec!["Giữ nguyên".into()];items.extend(setting.choices.iter().map(|(n,t)|format!("{n} · {t}")));let selected=v.and_then(|v|setting.choices.iter().position(|x|x.0==v)).map(|x|x+1).unwrap_or(0);combo(h,cb,&items,selected);send(h,cb,CB_SETDROPPEDWIDTH,310,0);}}}});}
fn collect_rows(h:HWND)->Result<(),String>{UI.with(|u|{let mut s=u.borrow_mut();let list=visible(s.group,s.page);s.draft.cpu.resize(plan::SETTINGS.len(),Pair::default());for (row,i) in list.into_iter().enumerate(){let setting=&plan::SETTINGS[i];if setting.readonly{continue}let val=|j:u32|->Result<Option<u32>,String>{let id=row as u32*2+j;if setting.choices.is_empty(){let t=read(h,EDIT_BASE+id);if t.trim().is_empty(){Ok(None)}else{Ok(Some(t.trim().parse::<u32>().map_err(|_|format!("Giá trị không hợp lệ: {}",setting.label))?))}}else{let n=sel(h,COMBO_BASE+id);Ok(if n==0{None}else{setting.choices.get(n-1).map(|x|x.0)})}};s.draft.cpu[i]=Pair{ac:val(0)?,dc:val(1)?};}Ok(())})}
pub fn refresh_status(h:HWND){
    if !UI.with(|u|u.borrow().created){return}
    let selected=config::active_profile().map(|m|m.label()).unwrap_or("Power Plan khác");
    let saver=match power::energy_state(){Some(true)=>"Bật",Some(false)=>"Tắt",None=>"Chưa xác định"};
    text(h,LIVE,&format!("   Windows đang dùng: {selected}   •   Energy Saver: {saver}"));
}
fn populate(h:HWND){let c=config::load().unwrap_or_default();UI.with(|u|{let s=u.borrow();text(h,TITLE,&format!("   Đang chỉnh: {}",s.mode.label()));for i in 0..2{if let Some(d)=s.displays.get(i as usize){text(h,MON_LABEL+i,&format!("Màn {} · {} ({} Hz)",i+1,d.title,d.hz));let mut values=vec!["Giữ nguyên".into()];values.extend(d.rates.iter().map(|r|format!("{r} Hz")));let n=s.draft.screens.iter().find(|x|x.id==d.id).and_then(|x|d.rates.iter().position(|r|*r==x.hz)).map(|x|x+1).unwrap_or(0);combo(h,MON_HZ+i,&values,n);}else{text(h,MON_LABEL+i,"Chưa kết nối");combo(h,MON_HZ+i,&["Giữ nguyên".into()],0);}}text(h,ENERGY,if s.mode==PowerMode::BestPerformance{"   Energy Saver của profile: Tắt"}else{"   Energy Saver của profile: Bật"});check(h,STARTUP,c.restore_on_login);});fill_rows(h);for id in [EDIT_ECO,EDIT_BAL,EDIT_PERF]{unsafe{InvalidateRect(ctrl(h,id),ptr::null(),1);}}refresh_status(h);}
fn select(h:HWND,m:PowerMode)->Result<(),String>{let c=config::load()?;UI.with(|u|{let mut s=u.borrow_mut();s.mode=m;s.draft=c.profiles[config::index(m)].clone();if let Some(id)=&c.managed[config::index(m)]{if let Ok(g)=plan::guid(id){s.draft.plan=Some(id.clone());s.draft.cpu=(0..plan::SETTINGS.len()).map(|i|if plan::SETTINGS[i].readonly{Pair::default()}else{Pair{ac:plan::read(&g,i,true),dc:plan::read(&g,i,false)}}).collect();}}s.initial=s.draft.clone();s.displays=display::enumerate();});populate(h);status(h,"Giữ trống để không thay đổi. Lưu riêng cho từng profile.");Ok(())}
pub fn show(h:HWND){let first=UI.with(|u|{let mut s=u.borrow_mut();let f=!s.created;s.created=true;f});if first{create(h);let m=config::load().ok().and_then(|c|c.last).and_then(PowerMode::from_stored_u32).or_else(config::active_profile).unwrap_or(PowerMode::Balanced);if let Err(e)=select(h,m){notice(h,&e);}if let Ok(c)=config::load(){if !c.last_report.is_empty(){status(h,&c.last_report);}}}else{refresh_status(h);}unsafe{ShowWindow(h,SW_SHOW);SetForegroundWindow(h);}}
fn draft(h:HWND)->Result<(PowerMode,Profile),String>{collect_rows(h)?;UI.with(|u|{let s=u.borrow();let mut p=s.draft.clone();if p.cpu.iter().any(|v|v.ac.is_some()||v.dc.is_some())&&p.plan.is_none(){p.plan=Some(plan::active()?);}for i in 0..2{if let Some(d)=s.displays.get(i as usize){let n=sel(h,MON_HZ+i);if n==0&&p.screens.iter().any(|x|x.id==d.id&&!d.rates.contains(&x.hz)){continue}p.screens.retain(|x|x.id!=d.id);if n>0{let hz=*d.rates.get(n-1).ok_or("Tần số không hợp lệ")?;p.screens.push(Screen{id:d.id.clone(),name:d.name.clone(),hz});}}}p.screens.sort_by(|a,b|a.id.cmp(&b.id));Ok((s.mode,p))})}
fn prepare_plan(c:&mut Config,m:PowerMode,p:&Profile,save_changes:bool)->Result<String,String>{
    let i=config::index(m);
    if let Some(id)=c.managed[i].clone(){plan::check_managed(&id)?;if save_changes{let g=plan::guid(&id)?;let mut delta=p.clone();for (i,v) in delta.cpu.iter_mut().enumerate().take(plan::SETTINGS.len()){if v.ac==plan::read(&g,i,true){v.ac=None}if v.dc==plan::read(&g,i,false){v.dc=None}}plan::write_profile(&delta,&id,plan::active()?==id)?;}return Ok(id)}
    if !p.cpu.iter().any(|v|v.ac.is_some()||v.dc.is_some()){return Err("Hãy lưu cấu hình CPU trước khi áp dụng profile".into())}
    let id=plan::duplicate(&format!("PowerProfile - {}",m.label()))?;
    if let Err(e)=plan::write_profile(p,&id,false){plan::delete_created(&id);return Err(e)}
    c.managed[i]=Some(id.clone());c.profiles[i].plan=Some(id.clone());
    if let Err(e)=config::save(c){c.managed[i]=None;plan::delete_created(&id);return Err(e)}Ok(id)
}
fn save_profile(h:HWND)->Result<PowerMode,String>{
    let(m,mut p)=draft(h)?;let mut c=config::load()?;let i=config::index(m);
    let mut delta=p.clone();let initial=UI.with(|u|u.borrow().initial.clone());
    if c.managed[i].is_some(){for (j,v) in delta.cpu.iter_mut().enumerate(){if let Some(old)=initial.cpu.get(j){if v.ac==old.ac{v.ac=None}if v.dc==old.dc{v.dc=None}}}}
    if c.profiles[i].screens!=p.screens{c.approved_screens[i].clear();}
    c.profiles[i]=p.clone();c.restore_on_login=checked(h,STARTUP);
    let id=prepare_plan(&mut c,m,&delta,true)?;
    plan::capture_from(&mut p,&id)?;c.profiles[i]=p.clone();config::save(&c)?;
    UI.with(|u|{let mut s=u.borrow_mut();s.initial=p.clone();s.draft=p;});populate(h);
    status(h,"Đã lưu. Đổi chế độ bằng System Tray; nếu plan đang dùng, thông số nguồn có thể đổi ngay.");Ok(m)
}
fn baseline(c:&mut Config)->Result<(),String>{if c.v21_original.is_none(){let mut p=Profile::default();p.plan=Some(plan::active()?);p.screens=display::capture();c.v21_mode=Some(power::actual_mode()?.to_stored_u32());c.v21_original=Some(p);config::save(c)?;}Ok(())}
fn apply_windows(c:&mut Config,m:PowerMode,id:&str)->Result<String,String>{
    let old_plan=plan::active()?;let old_mode=power::actual_mode()?;
    let old_energy=power::energy_state().ok_or("Không đọc được Energy Saver")?;
    let desired=m!=PowerMode::BestPerformance;
    if c.final_energy_original.is_none(){c.final_energy_original=Some(old_energy);}
    let changes=crate::overlay::prepare(m,id)?;
    for (old,new) in &changes{if old.value!=new.value&&!c.overlay_original.iter().any(|v|v.same_key(old)){c.overlay_original.push(old.clone());}}
    config::save(c)?;
    // Energy Saver can lock overlay selection. Release once, then restore desired state after selecting.
    if old_plan==id&&old_mode==m&&old_energy==desired&&changes.iter().all(|(a,b)|a.value==b.value){return Ok(format!("Energy Saver: {}",if desired{"Bật"}else{"Tắt"}));}
    if old_energy {power::set_energy_saver(false)?;}
    let result:Result<(),String>=(||{crate::overlay::commit(&changes)?;plan::activate(id)?;power::set_checked(m)?;crate::overlay::verify(&changes)?;if plan::active()?!=id{return Err("Power Plan bị thay đổi bên ngoài".into())}Ok(())})();
    if let Err(e)=result{let mut failures=Vec::new();if let Err(x)=crate::overlay::rollback(&changes){failures.push(x)}if let Err(x)=plan::activate(&old_plan){failures.push(x)}if let Err(x)=power::set_checked(old_mode){failures.push(x)}if let Err(x)=power::set_energy_saver(old_energy){failures.push(x)}return Err(format!("{e}; hoàn tác: {}",if failures.is_empty(){"OK".into()}else{failures.join(" | ")}))}
    // Do not force or loop when OS rejects the Energy Saver request. Keep verified plan and report partial success.
    let energy=match power::set_energy_saver(desired){Ok(())=>format!("Energy Saver: {}",if desired{"Bật"}else{"Tắt"}),Err(e)=>format!("Energy Saver chưa xác nhận: {e}")};
    if plan::active()?!=id{return Err("Windows đã đổi Power Plan bên ngoài sau khi áp dụng".into())}
    crate::overlay::verify(&changes)?;
    Ok(energy)
}
pub fn apply_mode(h:HWND,m:PowerMode,_quiet:bool,startup:bool){
    let r:Result<String,String>=(||{let mut c=config::load()?;let i=config::index(m);let p=c.profiles[i].clone();
    let id=c.managed[i].clone().ok_or("Chưa lưu Power Plan này; mở Cài đặt và lưu profile trước")?;plan::check_managed(&id)?;
    baseline(&mut c)?;let energy=apply_windows(&mut c,m,&id)?;
    let mut log=vec![format!("{}: Plan + Overlay OK",m.label()),energy];
    match display::apply(&p.screens){Ok(t)=>log.push(t),Err(e)=>log.push(format!("Màn hình chưa xác nhận: {e}"))};
    c.verified_modes[i]=true;c.last=Some(m.to_stored_u32());let msg=log.join(" | ");c.last_report=msg.clone();config::save(&c)?;Ok(msg)})();
    match r{Ok(t)=>{status(h,&t);refresh_status(h);if t.contains("chưa xác nhận"){crate::tray::report(h,&t);}},Err(e)=>{status(h,&e);if let Ok(mut c)=config::load(){c.last_report=e.clone();let _=config::save(&c);}crate::tray::report(h,&e);if !startup{refresh_status(h);}}}
}
fn restore_v21(_h:HWND,c:&mut Config)->Result<String,String>{let p=c.v21_original.clone().ok_or("Chưa có bản sao nguồn gốc")?;let id=p.plan.as_deref().ok_or("Không có Power Plan gốc")?;let m=c.v21_mode.and_then(PowerMode::from_stored_u32).ok_or("Không có Power Mode gốc")?;c.restore_on_login=false;config::save(c)?;if power::is_energy_saver_active(){power::set_energy_saver(false)?;}crate::overlay::restore(&c.overlay_original)?;plan::activate(id)?;power::set_checked(m)?;if let Some(v)=c.final_energy_original{power::set_energy_saver(v)?;}let d=display::apply(&p.screens)?;c.last=None;c.verified_modes=[false;3];c.overlay_original.clear();c.v21_original=None;c.v21_mode=None;c.final_energy_original=None;config::save(c)?;Ok(format!("Đã phục hồi nguồn gốc; {d}"))}
pub fn handle(h:HWND,id:u32)->bool{let result:Result<(),String>=(||{match id{
EDIT_ECO|EDIT_BAL|EDIT_PERF=>{let m=match id{EDIT_ECO=>PowerMode::BestPowerEfficiency,EDIT_PERF=>PowerMode::BestPerformance,_=>PowerMode::Balanced};let dirty=draft(h).map(|(_,p)|UI.with(|u|p!=u.borrow().initial)).unwrap_or(true);if !dirty||ask(h,"Chuyển profile chỉnh sửa? Thay đổi chưa lưu sẽ bị bỏ."){select(h,m)?;}},
GROUP|PREV|NEXT=>{collect_rows(h)?;UI.with(|u|{let mut s=u.borrow_mut();match id{GROUP=>{s.group=sel(h,GROUP);s.page=0},PREV=>s.page=s.page.saturating_sub(1),NEXT=>{let max=indices(s.group).len().div_ceil(ROWS).max(1)-1;s.page=(s.page+1).min(max)},_=>{}}});fill_rows(h);},
CAPTURE=>{let(m,mut p)=draft(h)?;let g=UI.with(|u|u.borrow().group);let old=p.cpu.clone();let c=config::load()?;if let Some(id)=&c.managed[config::index(m)]{plan::capture_from(&mut p,id)?;}else{plan::capture(&mut p)?;}if g==0{for i in 10..p.cpu.len(){p.cpu[i]=old.get(i).cloned().unwrap_or_default();}}else if g!=1{let ids=indices(g);for i in 0..p.cpu.len(){if !ids.contains(&i){p.cpu[i]=old.get(i).cloned().unwrap_or_default();}}}UI.with(|u|{let mut s=u.borrow_mut();s.mode=m;s.draft=p;s.displays=display::enumerate();});populate(h);status(h,"Đã đọc nhóm Power Plan đang chỉnh; giữ nguyên Hz đã chọn.");},
STARTUP=>{let mut c=config::load()?;c.restore_on_login=checked(h,STARTUP);config::save(&c)?;status(h,"Đã lưu tùy chọn đăng nhập. Profile cần được lưu trước.");},SAVE=>{save_profile(h)?;},
RESTORE=>{let mut c=config::load()?;if ask(h,"Khôi phục Power Plan và Overlay trước khi dùng app? Tắt tự áp dụng lúc đăng nhập. Không xóa các plan riêng."){let r=restore_v21(h,&mut c)?;check(h,STARTUP,false);status(h,&r);notice(h,&r);}},
OPEN_PLAN=>{let root=std::env::var_os("SystemRoot").ok_or("SystemRoot unavailable")?;std::process::Command::new(std::path::PathBuf::from(root).join("System32/control.exe")).arg("powercfg.cpl,,3").spawn().map_err(|e|e.to_string())?;},_=>return Ok(())}Ok(())})();if let Err(e)=result{status(h,&e);notice(h,&e);}refresh_status(h);true}
pub fn group_command(id:u32,notification:u32)->bool{id==GROUP&&notification==CBN_SELCHANGE as u32}
pub fn action_command(id:u32)->bool{matches!(id,EDIT_ECO|EDIT_BAL|EDIT_PERF|CAPTURE|SAVE|RESTORE|OPEN_PLAN|PREV|NEXT|STARTUP)}

// DRAWITEMSTRUCT layout from Win32; owner drawing runs only while visible.
#[repr(C)] struct DrawItem {ctl_type:u32,ctl_id:u32,item_id:u32,item_action:u32,item_state:u32,hwnd_item:HWND,hdc:HDC,rect:windows_sys::Win32::Foundation::RECT,item_data:usize}
pub fn draw_item(l:LPARAM)->isize{
    if l==0{return 0}
    unsafe{let d=&*(l as *const DrawItem);let(mode,accent,label)=match d.ctl_id{EDIT_ECO=>(PowerMode::BestPowerEfficiency,0x006d8431,"Tiết kiệm điện"),EDIT_BAL=>(PowerMode::Balanced,0x00a56425,"Cân bằng"),EDIT_PERF=>(PowerMode::BestPerformance,0x003768b7,"Hiệu năng cao"),_=>return 0};
    let selected=UI.with(|u|u.try_borrow().map(|s|s.mode==mode).unwrap_or(false));
    let bg=CreateSolidBrush(if selected{accent}else{0x00ffffff});let edge=CreateSolidBrush(accent);
    FillRect(d.hdc,&d.rect,bg);FrameRect(d.hdc,&d.rect,edge);DeleteObject(bg as _);DeleteObject(edge as _);
    let old=SelectObject(d.hdc,font() as _);SetBkMode(d.hdc,1);SetTextColor(d.hdc,if selected{0x00ffffff}else{accent});
    let mut rect=d.rect;let mut text=to_wide(label);DrawTextW(d.hdc,text.as_mut_ptr(),(text.len()-1) as i32,&mut rect,DT_CENTER|DT_VCENTER|DT_SINGLELINE);SelectObject(d.hdc,old);
    if d.item_state&0x10!=0{let mut r=d.rect;r.left+=3;r.right-=3;r.top+=3;r.bottom-=3;DrawFocusRect(d.hdc,&r);}1}
}
