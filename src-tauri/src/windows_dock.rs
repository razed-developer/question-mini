//! Windows shell AppBar registration. All functions run on the HWND owner thread.
use std::{cell::{Cell, RefCell}, collections::HashMap, rc::Rc, mem::size_of};
type Hwnd = isize;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Rect { left:i32, top:i32, right:i32, bottom:i32 }
#[repr(C)]
struct MonitorInfo { size:u32, monitor:Rect, work:Rect, flags:u32 }
#[repr(C)]
struct AppBarData { size:u32, hwnd:Hwnd, callback:u32, edge:u32, rect:Rect, param:isize }
type Subclass = unsafe extern "system" fn(Hwnd,u32,usize,isize,usize,usize)->isize;
#[link(name="shell32")]
extern "system" { fn SHAppBarMessage(message:u32,data:*mut AppBarData)->usize; }
#[link(name="user32")]
extern "system" {
    fn RegisterWindowMessageW(name:*const u16)->u32;
    fn MonitorFromWindow(hwnd:Hwnd, flags:u32)->isize;
    fn GetMonitorInfoW(monitor:isize, info:*mut MonitorInfo)->i32;
    fn GetDpiForWindow(hwnd:Hwnd)->u32;
    fn SetWindowPos(hwnd:Hwnd,after:Hwnd,x:i32,y:i32,cx:i32,cy:i32,flags:u32)->i32;
    fn GetWindowRect(hwnd:Hwnd,rect:*mut Rect)->i32;
    fn GetClientRect(hwnd:Hwnd,rect:*mut Rect)->i32;
    fn ClientToScreen(hwnd:Hwnd,point:*mut Point)->i32;
    fn PostMessageW(hwnd:Hwnd,msg:u32,w:usize,l:isize)->i32;
}
#[repr(C)]
struct Point {x:i32,y:i32}
#[link(name="dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd:Hwnd,attribute:u32,value:*const u32,size:u32)->i32;
    fn DwmGetWindowAttribute(hwnd:Hwnd,attribute:u32,value:*mut std::ffi::c_void,size:u32)->i32;
}
pub fn frame_appearance(window:&tauri::Window,docked:bool)->Result<(),String>{
    let hwnd=window.hwnd().map_err(|e|e.to_string())?.0 as Hwnd;
    // Windows 11-specific attributes: best effort on older Windows.
    let corner:u32=if docked{1}else{0}; // DWMWCP_DONOTROUND / DEFAULT
    let border:u32=if docked{0xfffffffe}else{0xffffffff}; // NONE / DEFAULT
    unsafe {
        DwmSetWindowAttribute(hwnd,33,&corner,4);
        DwmSetWindowAttribute(hwnd,34,&border,4);
        // Recalculate the non-client area after decoration/shadow changes.
        if SetWindowPos(hwnd,0,0,0,0,0,0x0037)==0{return Err("Windows could not refresh the sidebar frame".into());}
    }
    Ok(())
}
pub fn geometry(window:&tauri::Window)->Result<String,String>{
    let hwnd=window.hwnd().map_err(|e|e.to_string())?.0 as Hwnd;
    let mut monitor=MonitorInfo{size:size_of::<MonitorInfo>() as u32,monitor:Rect::default(),work:Rect::default(),flags:0};
    let mut outer=Rect::default();let mut client=Rect::default();let mut visible=Rect::default();
    let mut origin=Point{x:0,y:0};
    unsafe{
        if GetMonitorInfoW(MonitorFromWindow(hwnd,2),&mut monitor)==0||GetWindowRect(hwnd,&mut outer)==0||GetClientRect(hwnd,&mut client)==0||ClientToScreen(hwnd,&mut origin)==0{return Err("Unable to read sidebar geometry".into());}
        client.left+=origin.x;client.right+=origin.x;client.top+=origin.y;client.bottom+=origin.y;
        let dwm_ok=DwmGetWindowAttribute(hwnd,9,(&mut visible as *mut Rect).cast(),size_of::<Rect>() as u32)==0;
        let mut report=format!("DPI: {}\nMonitor: {:?}\nWork area: {:?}\nWindow: {:?}\nClient: {:?}\nDWM visible: {}\n",GetDpiForWindow(hwnd),monitor.monitor,monitor.work,outer,client,if dwm_ok{format!("{visible:?}")}else{"unavailable".into()});
        if let Some(d)=get(hwnd){report.push_str(&format!("AppBar reservation: {:?}\n",d.last.get()));}
        else{report.push_str("AppBar: not registered\n");}
        Ok(report)
    }
}
#[link(name="comctl32")]
extern "system" {
    fn SetWindowSubclass(hwnd:Hwnd,proc:Subclass,id:usize,data:usize)->i32;
    fn RemoveWindowSubclass(hwnd:Hwnd,proc:Subclass,id:usize)->i32;
    fn DefSubclassProc(hwnd:Hwnd,msg:u32,w:usize,l:isize)->isize;
}
const NEW:u32=0; const REMOVE:u32=1; const QUERY:u32=2; const SET:u32=3;
const ACTIVATE:u32=6; const WINDOW_POS_CHANGED:u32=9;
const LEFT:u32=0; const RIGHT:u32=2; const ID:usize=0x514d;
const REFLOW:usize=0x514d;
struct Dock { edge:u32, width:u32, callback:u32, taskbar_created:u32, busy:Cell<bool>, last:Cell<Option<Rect>> }
thread_local! { static DOCKS: RefCell<HashMap<Hwnd,Rc<Dock>>> = RefCell::new(HashMap::new()); }
fn get(hwnd:Hwnd)->Option<Rc<Dock>> { DOCKS.with(|d|d.borrow().get(&hwnd).cloned()) }
fn message(name:&str)->u32 { let s:Vec<u16>=name.encode_utf16().chain(Some(0)).collect();unsafe{RegisterWindowMessageW(s.as_ptr())} }
fn data(hwnd:Hwnd,d:&Dock)->AppBarData { AppBarData{size:size_of::<AppBarData>() as u32,hwnd,callback:d.callback,edge:d.edge,rect:Rect::default(),param:0} }
fn position(hwnd:Hwnd,d:&Dock)->Result<(),String>{
    if d.busy.replace(true){return Ok(());}
    let result=(||{
        let mut info=MonitorInfo{size:size_of::<MonitorInfo>() as u32,monitor:Rect::default(),work:Rect::default(),flags:0};
        if unsafe{GetMonitorInfoW(MonitorFromWindow(hwnd,2),&mut info)}==0{return Err("Cannot resolve docking monitor".into());}
        let dpi=unsafe{GetDpiForWindow(hwnd)}.max(96);
        let width=((d.width.clamp(320,800) as u64*dpi as u64+48)/96) as i32;
        let width=width.min((info.monitor.right-info.monitor.left).max(1));
        let mut bar=data(hwnd,d);bar.rect=info.monitor;
        if d.edge==LEFT{bar.rect.right=bar.rect.left+width;}else{bar.rect.left=bar.rect.right-width;}
        if unsafe{SHAppBarMessage(QUERY,&mut bar)}==0{return Err("Windows AppBar position query failed".into());}
        if d.edge==LEFT{bar.rect.right=bar.rect.left+width;}else{bar.rect.left=bar.rect.right-width;}
        let mut actual=Rect::default();
        if d.last.get()==Some(bar.rect) && unsafe{GetWindowRect(hwnd,&mut actual)}!=0 && actual==bar.rect{return Ok(());}
        if unsafe{SHAppBarMessage(SET,&mut bar)}==0{return Err("Windows AppBar reservation failed".into());}
        if unsafe{SetWindowPos(hwnd,0,bar.rect.left,bar.rect.top,bar.rect.right-bar.rect.left,bar.rect.bottom-bar.rect.top,0x0014)}==0{return Err("Windows AppBar move failed".into());}
        d.last.set(Some(bar.rect));Ok(())
    })();
    d.busy.set(false);result
}
unsafe extern "system" fn subclass(hwnd:Hwnd,msg:u32,w:usize,l:isize,_id:usize,_data:usize)->isize{
    if let Some(d)=get(hwnd){
        if msg==0x0082 { release(hwnd); }
        else if msg==d.callback {
            // ABN_POSCHANGED or our deferred display/DPI update.
            if w==1||w==REFLOW {if let Err(e)=position(hwnd,&d){eprintln!("AppBar reposition: {e}");}}
            return 0;
        } else if msg==d.taskbar_created {
            // Explorer restarted: re-register and restore reservation.
            d.last.set(None);
            let mut bar=data(hwnd,&d);SHAppBarMessage(NEW,&mut bar);
            PostMessageW(hwnd,d.callback,REFLOW,0);
        } else if msg==0x0112 && matches!(w&0xfff0,0xf000|0xf010|0xf020|0xf030) {
            // Docked mode is resized via settings, not Windows Snap or dragging.
            return 0;
        } else if msg==0x00a3 { return 0; }
        else if msg==0x0006 {let mut bar=data(hwnd,&d);SHAppBarMessage(ACTIVATE,&mut bar);}
        else if msg==0x0047 && !d.busy.get(){let mut bar=data(hwnd,&d);SHAppBarMessage(WINDOW_POS_CHANGED,&mut bar);}
        else if msg==0x007e||msg==0x02e0 {d.last.set(None);PostMessageW(hwnd,d.callback,REFLOW,0);}
    }
    DefSubclassProc(hwnd,msg,w,l)
}
pub fn reserve(window:&tauri::Window,side:&str,width:u32)->Result<(),String>{
    let hwnd=window.hwnd().map_err(|e|e.to_string())?.0 as Hwnd;
    release(hwnd);
    let d=Rc::new(Dock{edge:if side=="left"{LEFT}else{RIGHT},width,callback:message("QuestionMini.AppBar"),taskbar_created:message("TaskbarCreated"),busy:Cell::new(false),last:Cell::new(None)});
    if d.callback==0||d.taskbar_created==0{return Err("Cannot register Windows AppBar message".into());}
    if unsafe{SetWindowSubclass(hwnd,subclass,ID,0)}==0{return Err("Cannot install Windows AppBar callback".into());}
    DOCKS.with(|m|m.borrow_mut().insert(hwnd,d.clone()));
    let mut bar=data(hwnd,&d);
    if unsafe{SHAppBarMessage(NEW,&mut bar)}==0{release(hwnd);return Err("Windows refused AppBar registration".into());}
    if let Err(e)=position(hwnd,&d){release(hwnd);return Err(e);}
    Ok(())
}
fn release(hwnd:Hwnd){
    let dock=DOCKS.with(|m|m.borrow_mut().remove(&hwnd));
    if let Some(d)=dock {unsafe{let mut bar=data(hwnd,&d);SHAppBarMessage(REMOVE,&mut bar);RemoveWindowSubclass(hwnd,subclass,ID);}}
}
pub fn undock(window:&tauri::Window){if let Ok(h)=window.hwnd(){release(h.0 as Hwnd);}}
