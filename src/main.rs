#![windows_subsystem = "windows"]
mod debug;mod menu;mod power;mod tray;mod util;mod config;mod plan;mod display;mod overlay;mod ui;
pub(crate) use debug::debug_log;
use std::{ptr,sync::atomic::{AtomicBool,AtomicU32,Ordering}};
use windows_sys::Win32::{Foundation::{CloseHandle,ERROR_ALREADY_EXISTS,GetLastError,HWND,LPARAM,LRESULT,WPARAM},System::Threading::CreateMutexW,UI::WindowsAndMessaging::*};
use power::PowerMode;use util::to_wide;
const POLL:usize=1;const RESTORE_LOGIN:usize=2;
const SHOW_SETTINGS:u32=WM_APP+10;const EXIT_APP:u32=WM_APP+11;
static TASKBAR_CREATED:AtomicU32=AtomicU32::new(0);static LAST:AtomicU32=AtomicU32::new(u32::MAX);static BUSY:AtomicBool=AtomicBool::new(false);
struct Busy;impl Drop for Busy{fn drop(&mut self){BUSY.store(false,Ordering::Release);}}
fn busy()->Option<Busy>{if BUSY.swap(true,Ordering::AcqRel){None}else{Some(Busy)}}
fn refresh(h:HWND,force:bool){let m=config::active_profile();let n=m.map(|m|m.to_stored_u32()).unwrap_or(u32::MAX);if force||LAST.swap(n,Ordering::AcqRel)!=n{LAST.store(n,Ordering::Release);match m{Some(m)=>tray::update_tray_icon(h,m),None=>tray::unknown_tray_icon(h)}}}
fn apply(h:HWND,m:PowerMode,quiet:bool,startup:bool){unsafe{KillTimer(h,RESTORE_LOGIN);}if let Some(_guard)=busy(){ui::apply_mode(h,m,quiet,startup);refresh(h,true);}}
unsafe extern "system" fn wnd_proc(h:HWND,msg:u32,w:WPARAM,l:LPARAM)->LRESULT{
    if msg!=0 && msg==TASKBAR_CREATED.load(Ordering::Acquire){tray::add_tray_icon(h,config::active_profile().unwrap_or(PowerMode::Balanced));refresh(h,true);return 0}
    match msg{
        tray::WM_TRAY_ICON=>{if BUSY.load(Ordering::Acquire){return 0}match (l&0xffff)as u32{WM_RBUTTONUP=>{refresh(h,true);menu::show_context_menu(h);},WM_LBUTTONDBLCLK=>{ui::show(h);},_=>{}}0},
        SHOW_SETTINGS=>{if !BUSY.load(Ordering::Acquire){ui::show(h);}0},
        EXIT_APP=>{if !BUSY.load(Ordering::Acquire){DestroyWindow(h);}0},
        WM_COMMAND=>{let id=(w&0xffff)as u32;match id{menu::IDM_QUIT=>{if !BUSY.load(Ordering::Acquire){DestroyWindow(h);}},menu::IDM_SETTINGS=>ui::show(h),menu::IDM_ABOUT=>{MessageBoxW(h,to_wide("PowerProfile 1.0 - Windows 11\nDựa trên powermode-tray của Akira Shimosako.\nKhông cài service, không thay thế phím tắt.").as_ptr(),to_wide("Giới thiệu PowerProfile").as_ptr(),MB_OK);},_=>{if let Some(m)=PowerMode::from_menu_id(id){apply(h,m,true,false);}else if ui::action_command(id)||ui::group_command(id,(w>>16)as u32){if let Some(_guard)=busy(){ui::handle(h,id);refresh(h,true);}}}}0},
        WM_TIMER=>{match w{POLL=>{refresh(h,false);if IsWindowVisible(h)!=0{ui::refresh_status(h);}},RESTORE_LOGIN=>{KillTimer(h,RESTORE_LOGIN);if let Ok(c)=config::load(){if c.restore_on_login{apply(h,PowerMode::BestPowerEfficiency,true,true);}}},_=>{}}0},
        WM_DRAWITEM=>ui::draw_item(l),WM_CTLCOLORSTATIC=>ui::color_static(w,l),WM_ERASEBKGND=>ui::erase(h,w),WM_CLOSE=>{ShowWindow(h,SW_HIDE);0},WM_QUERYENDSESSION=>1,WM_ENDSESSION=>{if w!=0{DestroyWindow(h);}0},
        WM_DESTROY=>{KillTimer(h,POLL);KillTimer(h,RESTORE_LOGIN);tray::remove_tray_icon(h);power::shutdown_energy_saver_tracking();PostQuitMessage(0);0},
        _=>tray::default_proc(h,msg,w,l)
    }
}
fn main(){unsafe{let args:Vec<String>=std::env::args().collect();let class=to_wide("PowerProfileTrayClass");let mutex=CreateMutexW(ptr::null(),0,to_wide("Local\\PowerProfile").as_ptr());if mutex.is_null(){return}let exists=GetLastError()==ERROR_ALREADY_EXISTS;if exists{let h=FindWindowW(class.as_ptr(),ptr::null());if !h.is_null(){PostMessageW(h,if args.iter().any(|a|a=="--quit"){EXIT_APP}else{SHOW_SETTINGS},0,0);}CloseHandle(mutex);return}if args.iter().any(|a|a=="--quit"){CloseHandle(mutex);return}let h=tray::create_hidden_window(wnd_proc);if h.is_null(){CloseHandle(mutex);return}TASKBAR_CREATED.store(RegisterWindowMessageW(to_wide("TaskbarCreated").as_ptr()),Ordering::Release);power::init_energy_saver_tracking();tray::add_tray_icon(h,config::active_profile().unwrap_or(PowerMode::Balanced));refresh(h,true);SetTimer(h,POLL,15000,None);if args.iter().any(|a|a=="--tray"){if config::load().map(|c|c.restore_on_login).unwrap_or(false){SetTimer(h,RESTORE_LOGIN,15000,None);}}else{ui::show(h);}let mut msg:MSG=std::mem::zeroed();while GetMessageW(&mut msg,ptr::null_mut(),0,0)>0{TranslateMessage(&msg);DispatchMessageW(&msg);}CloseHandle(mutex);}}
