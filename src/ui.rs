//! Native Win32 settings UI; no browser runtime or additional resident processes.
use std::{cell::RefCell,ptr};
use windows_sys::Win32::{Foundation::{HWND,LPARAM,WPARAM},System::LibraryLoader::GetModuleHandleW,UI::WindowsAndMessaging::*};
use crate::{config::{self,Config,Pair,Profile,Screen},display,msi,plan,power::{self,PowerMode},util::to_wide};
pub const EDIT_ECO:u32=3001;pub const EDIT_BAL:u32=3002;pub const EDIT_PERF:u32=3003;
const CAPTURE:u32=3010; const SAVE:u32=3011; const APPLY:u32=3012; const RESTORE:u32=3013; const MSI_REFRESH:u32=3014; const STARTUP:u32=3016; const OPEN_PLAN:u32=3017; const STATUS:u32=3018; const TITLE:u32=3019; const MSI_LABEL:u32=3020; const MSI_INFO:u32=3021; const MON_LABEL:u32=3030; const MON_HZ:u32=3040; const GROUP:u32=3050; const PREV:u32=3051; const NEXT:u32=3052; const PAGE:u32=3053; const HEADER:u32=3054; const ROW_LABEL:u32=3100; const EDIT_BASE:u32=3200; const COMBO_BASE:u32=3300; const ROWS:usize=10;
struct State {mode:PowerMode,draft:Profile,displays:Vec<display::Display>,created:bool,group:usize,page:usize}
thread_local!{static UI:RefCell<State>=RefCell::new(State{mode:PowerMode::Balanced,draft:Profile::default(),displays:vec![],created:false,group:0,page:0});}
fn groups()->Vec<&'static str>{let mut v=vec!["Thông dụng (10 mục)","Tất cả (169 mục)"];for s in &plan::SETTINGS{if !v.contains(&s.group){v.push(s.group);}}v}
fn indices(group:usize)->Vec<usize>{let gs=groups();match group{0=>(0..10).collect(),1=>(0..plan::SETTINGS.len()).collect(),n=>plan::SETTINGS.iter().enumerate().filter(|(_,s)|gs.get(n)==Some(&s.group)).map(|(i,_)|i).collect()}}
fn visible(group:usize,page:usize)->Vec<usize>{indices(group).into_iter().skip(page*ROWS).take(ROWS).collect()}
fn child(parent:HWND,class:&str,label:&str,x:i32,y:i32,w:i32,h:i32,id:u32,style:u32)->HWND{unsafe{let handle=CreateWindowExW(if class=="EDIT"{WS_EX_CLIENTEDGE}else{0},to_wide(class).as_ptr(),to_wide(label).as_ptr(),WS_CHILD|WS_VISIBLE|style,x,y,w,h,parent,id as usize as HMENU,GetModuleHandleW(ptr::null()),ptr::null());SendMessageW(handle,WM_SETFONT,font() as WPARAM,1);handle}}
use windows_sys::Win32::Graphics::Gdi::*;
use std::sync::OnceLock;
fn font()->HFONT{static FONT:OnceLock<usize>=OnceLock::new();*FONT.get_or_init(||unsafe{let f=CreateFontW(-16,0,0,0,400,0,0,0,1,0,0,5,0,to_wide("Segoe UI").as_ptr());if f.is_null(){GetStockObject(DEFAULT_GUI_FONT) as usize}else{f as usize}}) as HFONT}
fn brush(rgb:u32)->HBRUSH{static BG:OnceLock<usize>=OnceLock::new();static BLUE:OnceLock<usize>=OnceLock::new();let slot=if rgb==0x00e8ded3{&BLUE}else{&BG};*slot.get_or_init(||unsafe{CreateSolidBrush(rgb) as usize}) as HBRUSH}
pub fn color_static(w:WPARAM,l:LPARAM)->isize{unsafe{let dc=w as HDC;let id=GetDlgCtrlID(l as HWND);let heading=id==HEADER as i32||id==TITLE as i32||id==PAGE as i32;let bg=if heading{0x00e8ded3}else{0x00f7f5f2};SetBkColor(dc,bg);SetTextColor(dc,if heading{0x00804818}else{0x00382d22});brush(bg) as isize}}
pub fn erase(h:HWND,w:WPARAM)->isize{unsafe{let mut r=std::mem::zeroed();GetClientRect(h,&mut r);FillRect(w as HDC,&r,brush(0x00f7f5f2));}1}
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
    static_label(h,"   POWERPROFILE   /   Quản lý năng lượng Windows 11",20,12,720,HEADER);
    button(h,"Tiết kiệm điện",20,44,232,EDIT_ECO);button(h,"Cân bằng",264,44,232,EDIT_BAL);button(h,"Hiệu năng cao",508,44,232,EDIT_PERF);
    static_label(h,"",20,82,720,TITLE);
    child(h,"COMBOBOX","",20,112,330,260,GROUP,WS_TABSTOP|WS_VSCROLL|CBS_DROPDOWNLIST as u32);
    combo(h,GROUP,&groups().iter().map(|x|x.to_string()).collect::<Vec<_>>(),0);
    button(h,"‹ Trước",358,110,82,PREV);button(h,"Sau ›",446,110,82,NEXT);static_label(h,"",540,115,200,PAGE);
    static_label(h,"Thông số nguồn điện (trống = giữ nguyên)",20,145,435,0);static_label(h,"Cắm sạc",466,145,128,0);static_label(h,"Dùng pin",602,145,138,0);
    for i in 0..ROWS{let y=172+i as i32*27;static_label(h,"",24,y+3,435,ROW_LABEL+i as u32);for (j,x) in [(0u32,466),(1,602)]{let id=i as u32*2+j;child(h,"EDIT","",x,y,132,25,EDIT_BASE+id,WS_TABSTOP|ES_NUMBER as u32|ES_AUTOHSCROLL as u32);child(h,"COMBOBOX","",x,y,132,240,COMBO_BASE+id,WS_TABSTOP|WS_VSCROLL|CBS_DROPDOWNLIST as u32);}}
    static_label(h,"MÀN HÌNH  •  Tần số quét ở độ phân giải hiện tại",20,449,720,0);
    for i in 0..2{let y=476+i as i32*29;static_label(h,"",24,y+3,435,MON_LABEL+i);child(h,"COMBOBOX","",466,y,274,180,MON_HZ+i,WS_TABSTOP|WS_VSCROLL|CBS_DROPDOWNLIST as u32);}
    static_label(h,"MSI USER SCENARIO  •  Mục tiêu / trạng thái",20,538,720,0);
    child(h,"COMBOBOX","",24,562,220,160,MSI_LABEL,WS_TABSTOP|WS_VSCROLL|CBS_DROPDOWNLIST as u32);button(h,"Đọc trạng thái",252,560,140,MSI_REFRESH);static_label(h,"Chưa xác minh",400,565,340,MSI_INFO);
    child(h,"BUTTON","Khởi động: áp dụng Tiết kiệm điện một lần sau 15 giây",24,598,710,25,STARTUP,WS_TABSTOP|BS_AUTOCHECKBOX as u32);
    button(h,"Đọc cấu hình Windows",20,631,179,CAPTURE);button(h,"Power Options",207,631,150,OPEN_PLAN);button(h,"Lưu profile",365,631,172,SAVE);button(h,"Lưu và áp dụng",545,631,195,APPLY);
    button(h,"Khôi phục trước v2.1",20,669,179,RESTORE);child(h,"STATIC","",207,670,533,63,STATUS,0);
}
fn labels(_m:PowerMode)->Vec<String>{["Giữ nguyên","ECO-Silent","Balanced","Smart Auto","Extreme Performance"].iter().map(|v|v.to_string()).collect()}
fn fill_rows(h:HWND){UI.with(|u|{let s=u.borrow();let list=visible(s.group,s.page);let total=indices(s.group).len().div_ceil(ROWS).max(1);text(h,PAGE,&format!("Trang {} / {}",s.page+1,total));enable(h,PREV,s.page>0);enable(h,NEXT,s.page+1<total);for row in 0..ROWS{let rid=ROW_LABEL+row as u32;let item=list.get(row).copied();text(h,rid,item.map(|i|plan::SETTINGS[i].label).unwrap_or(""));for (j,ac) in [(0,true),(1,false)]{let id=row as u32*2+j;let edit=EDIT_BASE+id;let cb=COMBO_BASE+id;let Some(i)=item else{show_ctrl(h,edit,false);show_ctrl(h,cb,false);continue};let setting=&plan::SETTINGS[i];let pair=s.draft.cpu.get(i).cloned().unwrap_or_default();let v=if setting.readonly{plan::active().ok().and_then(|a|plan::guid(&a).ok()).and_then(|g|plan::read(&g,i,ac))}else if ac{pair.ac}else{pair.dc};if setting.choices.is_empty(){show_ctrl(h,cb,false);show_ctrl(h,edit,true);enable(h,edit,!setting.readonly);text(h,edit,&v.map(|n|n.to_string()).unwrap_or_default());}else{show_ctrl(h,edit,false);show_ctrl(h,cb,true);enable(h,cb,!setting.readonly);let mut items=vec!["Giữ nguyên".into()];items.extend(setting.choices.iter().map(|(n,t)|format!("{n} · {t}")));let selected=v.and_then(|v|setting.choices.iter().position(|x|x.0==v)).map(|x|x+1).unwrap_or(0);combo(h,cb,&items,selected);}}}});}
fn collect_rows(h:HWND)->Result<(),String>{UI.with(|u|{let mut s=u.borrow_mut();let list=visible(s.group,s.page);s.draft.cpu.resize(plan::SETTINGS.len(),Pair::default());for (row,i) in list.into_iter().enumerate(){let setting=&plan::SETTINGS[i];if setting.readonly{continue}let val=|j:u32|->Result<Option<u32>,String>{let id=row as u32*2+j;if setting.choices.is_empty(){let t=read(h,EDIT_BASE+id);if t.trim().is_empty(){Ok(None)}else{Ok(Some(t.trim().parse::<u32>().map_err(|_|format!("Giá trị không hợp lệ: {}",setting.label))?))}}else{let n=sel(h,COMBO_BASE+id);Ok(if n==0{None}else{setting.choices.get(n-1).map(|x|x.0)})}};s.draft.cpu[i]=Pair{ac:val(0)?,dc:val(1)?};}Ok(())})}
fn populate(h:HWND){let c=config::load().unwrap_or_default();UI.with(|u|{let s=u.borrow();text(h,TITLE,&format!("   Đang chỉnh: {}   |   Windows: {}",s.mode.label(),power::actual_mode().map(|m|m.label()).unwrap_or("Chưa xác định")));for i in 0..2{if let Some(d)=s.displays.get(i as usize){text(h,MON_LABEL+i,&format!("{} - {} ({} Hz)",d.name,d.title,d.hz));let mut values=vec!["Giữ nguyên".into()];values.extend(d.rates.iter().map(|r|format!("{r} Hz")));let n=s.draft.screens.iter().find(|x|x.id==d.id).and_then(|x|d.rates.iter().position(|r|*r==x.hz)).map(|x|x+1).unwrap_or(0);combo(h,MON_HZ+i,&values,n);}else{text(h,MON_LABEL+i,"Chưa kết nối");combo(h,MON_HZ+i,&["Giữ nguyên".into()],0);}}let values=labels(s.mode);let n=values.iter().position(|x|x==&s.draft.msi_label).unwrap_or(0);combo(h,MSI_LABEL,&values,n);check(h,STARTUP,c.restore_on_login);});fill_rows(h);refresh_msi(h);}
fn refresh_msi(h:HWND){text(h,MSI_INFO,&msi::status());}
fn select(h:HWND,m:PowerMode)->Result<(),String>{let c=config::load()?;UI.with(|u|{let mut s=u.borrow_mut();s.mode=m;s.draft=c.profiles[config::index(m)].clone();if let Some(id)=&c.managed[config::index(m)]{if let Ok(g)=plan::guid(id){s.draft.plan=Some(id.clone());for (i,pair) in s.draft.cpu.iter_mut().enumerate().take(plan::SETTINGS.len()){if pair.ac.is_some(){pair.ac=plan::read(&g,i,true);}if pair.dc.is_some(){pair.dc=plan::read(&g,i,false);}}}}s.displays=display::enumerate();});populate(h);status(h,"Giữ trống để không thay đổi. Lưu riêng cho từng profile.");Ok(())}
pub fn show(h:HWND){let first=UI.with(|u|{let mut s=u.borrow_mut();let f=!s.created;s.created=true;f});if first{create(h);let m=config::load().ok().and_then(|c|c.last).and_then(PowerMode::from_stored_u32).or_else(||power::actual_mode().ok()).unwrap_or(PowerMode::Balanced);if let Err(e)=select(h,m){notice(h,&e);}if let Ok(c)=config::load(){if !c.last_report.is_empty(){status(h,&c.last_report);}}}else{refresh_msi(h);}unsafe{ShowWindow(h,SW_SHOW);SetForegroundWindow(h);}}
fn draft(h:HWND)->Result<(PowerMode,Profile),String>{collect_rows(h)?;UI.with(|u|{let s=u.borrow();let mut p=s.draft.clone();if p.cpu.iter().any(|v|v.ac.is_some()||v.dc.is_some())&&p.plan.is_none(){p.plan=Some(plan::active()?);}plan::validate(&p)?;for i in 0..2{if let Some(d)=s.displays.get(i as usize){p.screens.retain(|x|x.id!=d.id);let n=sel(h,MON_HZ+i);if n>0{let hz=*d.rates.get(n-1).ok_or("Tần số không hợp lệ")?;p.screens.push(Screen{id:d.id.clone(),name:d.name.clone(),hz});}}}p.screens.sort_by(|a,b|a.id.cmp(&b.id));let choices=labels(s.mode);p.msi_label=choices.get(sel(h,MSI_LABEL)).ok_or("Chế độ MSI không hợp lệ")?.clone();p.msi_index=None;Ok((s.mode,p))})}
fn prepare_plan(c:&mut Config,m:PowerMode,p:&Profile,save_changes:bool)->Result<String,String>{
    let i=config::index(m);plan::validate(p)?;
    if let Some(id)=c.managed[i].clone(){plan::check_managed(&id)?;if save_changes{plan::write_profile(p,&id,plan::active()?==id)?;}return Ok(id)}
    if !p.cpu.iter().any(|v|v.ac.is_some()||v.dc.is_some()){return Err("Hãy lưu cấu hình CPU trước khi áp dụng profile".into())}
    let id=plan::duplicate(&format!("PowerProfile - {}",m.label()))?;
    if let Err(e)=plan::write_profile(p,&id,false){plan::delete_created(&id);return Err(e)}
    c.managed[i]=Some(id.clone());c.profiles[i].plan=Some(id.clone());
    if let Err(e)=config::save(c){c.managed[i]=None;plan::delete_created(&id);return Err(e)}Ok(id)
}
fn save_profile(h:HWND)->Result<PowerMode,String>{let(m,mut p)=draft(h)?;let mut c=config::load()?;let i=config::index(m);if c.profiles[i].screens!=p.screens{c.approved_screens[i].clear();}c.profiles[i]=p.clone();c.verified_modes[i]=false;c.restore_on_login=checked(h,STARTUP);let id=prepare_plan(&mut c,m,&p,true)?;p.plan=Some(id);c.profiles[i]=p.clone();config::save(&c)?;UI.with(|u|u.borrow_mut().draft=p);status(h,"Đã lưu Power Plan riêng (plan đang dùng có thể đổi ngay).");Ok(m)}
fn baseline(c:&mut Config)->Result<(),String>{if c.v21_original.is_none(){let mut p=Profile::default();p.plan=Some(plan::active()?);p.screens=display::capture();c.v21_mode=Some(power::actual_mode()?.to_stored_u32());c.v21_original=Some(p);config::save(c)?;}Ok(())}
fn apply_windows(c:&mut Config,m:PowerMode,id:&str)->Result<(),String>{
    let old_plan=plan::active()?;let old_mode=power::actual_mode()?;
    if power::is_energy_saver_active()&&m!=PowerMode::BestPowerEfficiency{return Err("Windows đang bật Energy Saver; hãy tắt thủ công trước khi chuyển".into())}
    let changes=crate::overlay::prepare(m,id)?;
    for (old,new) in &changes{if old.value!=new.value&&!c.overlay_original.iter().any(|v|v.same_key(old)){c.overlay_original.push(old.clone());}}
    config::save(c)?; // durable backup BEFORE any overlay write
    let result: Result<(), String>=(||{crate::overlay::commit(&changes)?;plan::activate(id)?;power::set_checked(m)?;crate::overlay::verify(&changes)?;if plan::active()?!=id{return Err("Power Plan bị thay đổi bên ngoài".into())}Ok(())})();
    if let Err(e)=result{let mut failures=Vec::new();if let Err(x)=crate::overlay::rollback(&changes){failures.push(x)}if let Err(x)=plan::activate(&old_plan){failures.push(x)}if let Err(x)=power::set_checked(old_mode){failures.push(x)}return Err(format!("{e}; hoàn tác: {}",if failures.is_empty(){"OK".into()}else{failures.join(" | ")}))}Ok(())
}
pub fn apply_mode(h:HWND,m:PowerMode,quiet:bool,startup:bool){let r:Result<String,String>=(||{let mut c=config::load()?;let i=config::index(m);let p=c.profiles[i].clone();if startup&&(!c.verified_modes[i]||c.managed[i].is_none()){return Err("Chưa thiết lập Power Plan v2.1; áp dụng thủ công một lần trước".into())}baseline(&mut c)?;let id=prepare_plan(&mut c,m,&p,false)?;if !startup{for other in [PowerMode::Balanced,PowerMode::BestPerformance,PowerMode::BestPowerEfficiency]{let j=config::index(other);if c.managed[j].is_none(){let saved=c.profiles[j].clone();if saved.cpu.iter().any(|v|v.ac.is_some()||v.dc.is_some()){prepare_plan(&mut c,other,&saved,false)?;}}}}apply_windows(&mut c,m,&id)?;
    let mut log=vec![format!("{}: Plan + Overlay OK",m.label())];
    let approved=c.approved_screens[i].clone();let wanted=if startup{approved.as_slice()}else{p.screens.as_slice()};
    let confirmed=wanted.iter().all(|s|approved.contains(s));
    match display::apply(h,wanted,!startup&&!confirmed){Ok(t)=>{log.push(t);if !startup{let live=display::enumerate();c.approved_screens[i]=p.screens.iter().filter(|s|live.iter().any(|d|d.id==s.id&&d.hz==s.hz)).cloned().collect();}},Err(e)=>log.push(format!("Màn hình: {e}"))};
    if startup&&p.screens.as_slice()!=approved.as_slice(){log.push("Hz chưa xác nhận: bỏ qua".into());}let expected_overlay=crate::overlay::prepare(m,&id);
    match msi::apply_target(&p.msi_label){Ok(t)=>log.push(t),Err(e)=>log.push(e)};
    let windows_check:Result<(),String>=(||{
        if plan::active()?!=id || power::actual_mode()?!=m{return Err("MSI đã đổi chế độ nguồn".into())}
        match &expected_overlay{Ok(entries)=>crate::overlay::verify(entries)?,Err(e)=>return Err(e.clone())};Ok(())
    })();
    let mut windows_ok=true;
    if let Err(e)=windows_check{log.push(e);match apply_windows(&mut c,m,&id){Ok(())=>log.push("Đã đồng bộ lại nguồn một lần".into()),Err(e)=>{windows_ok=false;log.push(format!("Nguồn chưa xác nhận: {e}"));}}}
    c.verified_modes[i]=windows_ok;c.last=Some(m.to_stored_u32());let msg=log.join(" | ");c.last_report=msg.clone();config::save(&c)?;Ok(msg)})();match r{Ok(t)=>{status(h,&t);refresh_msi(h);UI.with(|u|{let s=u.borrow();text(h,TITLE,&format!("   Đang chỉnh: {}   |   Windows: {}",s.mode.label(),power::actual_mode().map(|m|m.label()).unwrap_or("Chưa xác định")));});if !quiet{notice(h,&t);}},Err(e)=>{status(h,&e);if let Ok(mut c)=config::load(){c.last_report=e.clone();let _=config::save(&c);}if !startup{notice(h,&e);}}}}
fn restore_v21(h:HWND,c:&mut Config)->Result<String,String>{let p=c.v21_original.clone().ok_or("Chưa có bản sao v2.1")?;let id=p.plan.as_deref().ok_or("Không có Power Plan gốc")?;let m=c.v21_mode.and_then(PowerMode::from_stored_u32).ok_or("Không có Power Mode gốc")?;c.restore_on_login=false;config::save(c)?;crate::overlay::restore(&c.overlay_original)?;plan::activate(id)?;power::set_checked(m)?;let d=display::apply(h,&p.screens,true)?;c.last=None;c.verified_modes=[false;3];c.overlay_original.clear();c.v21_original=None;c.v21_mode=None;config::save(c)?;Ok(format!("Đã phục hồi Plan + Overlay trước v2.1; {d}"))}
pub fn handle(h:HWND,id:u32)->bool{let result:Result<(),String>=(||{match id{
EDIT_ECO|EDIT_BAL|EDIT_PERF=>{let m=match id{EDIT_ECO=>PowerMode::BestPowerEfficiency,EDIT_PERF=>PowerMode::BestPerformance,_=>PowerMode::Balanced};if ask(h,"Chuyển profile chỉnh sửa? Thay đổi chưa lưu sẽ bị bỏ."){select(h,m)?;}},
GROUP|PREV|NEXT=>{collect_rows(h)?;UI.with(|u|{let mut s=u.borrow_mut();match id{GROUP=>{s.group=sel(h,GROUP);s.page=0},PREV=>s.page=s.page.saturating_sub(1),NEXT=>{let max=indices(s.group).len().div_ceil(ROWS).max(1)-1;s.page=(s.page+1).min(max)},_=>{}}});fill_rows(h);},
CAPTURE=>{let(m,mut p)=draft(h)?;let g=UI.with(|u|u.borrow().group);let old=p.cpu.clone();let c=config::load()?;if let Some(id)=&c.managed[config::index(m)]{plan::capture_from(&mut p,id)?;}else{plan::capture(&mut p)?;}if g==0{for i in 10..p.cpu.len(){p.cpu[i]=old.get(i).cloned().unwrap_or_default();}}else if g!=1{let ids=indices(g);for i in 0..p.cpu.len(){if !ids.contains(&i){p.cpu[i]=old.get(i).cloned().unwrap_or_default();}}}p.screens=display::capture();UI.with(|u|{let mut s=u.borrow_mut();s.mode=m;s.draft=p;s.displays=display::enumerate();});populate(h);status(h,"Đã đọc nhóm Power Plan đang chỉnh và màn hình hiện tại.");},
STARTUP=>{let mut c=config::load()?;c.restore_on_login=checked(h,STARTUP);config::save(&c)?;status(h,"Đã lưu tùy chọn đăng nhập. Cần áp dụng profile thủ công trước.");},SAVE=>{save_profile(h)?;},APPLY=>{let m=save_profile(h)?;apply_mode(h,m,false,false);},MSI_REFRESH=>{refresh_msi(h);status(h,"Đã đọc trạng thái MSI.");},
RESTORE=>{let mut c=config::load()?;if ask(h,"Khôi phục Power Plan và Overlay trước v2.1? Tắt tự áp dụng lúc đăng nhập. Không xóa các plan riêng."){let r=restore_v21(h,&mut c)?;check(h,STARTUP,false);status(h,&r);notice(h,&r);}},
OPEN_PLAN=>{let root=std::env::var_os("SystemRoot").ok_or("SystemRoot unavailable")?;std::process::Command::new(std::path::PathBuf::from(root).join("System32/control.exe")).arg("powercfg.cpl,,3").spawn().map_err(|e|e.to_string())?;},_=>return Ok(())}Ok(())})();if let Err(e)=result{status(h,&e);notice(h,&e);}true}
pub fn group_command(id:u32,notification:u32)->bool{id==GROUP&&notification==CBN_SELCHANGE as u32}
pub fn action_command(id:u32)->bool{matches!(id,EDIT_ECO|EDIT_BAL|EDIT_PERF|CAPTURE|SAVE|APPLY|MSI_REFRESH|RESTORE|OPEN_PLAN|PREV|NEXT|STARTUP)}
