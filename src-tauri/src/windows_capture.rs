//! Explicit capture of the last focused external window. Only an HWND/PID
//! is tracked; no image is read or stored until the user clicks Capture.
use std::{ffi::c_void, mem::size_of, ptr, sync::{Mutex,atomic::{AtomicBool,Ordering}},thread,time::Duration};
type Handle=isize;
#[repr(C)]
#[derive(Default)]
struct Rect {left:i32,top:i32,right:i32,bottom:i32}
#[repr(C)]
#[derive(Clone,Copy)]
struct BitmapInfoHeader {size:u32,width:i32,height:i32,planes:u16,bit_count:u16,compression:u32,size_image:u32,x_pixels:i32,y_pixels:i32,colors_used:u32,colors_important:u32}
#[link(name="user32")]
extern "system" {
 fn GetForegroundWindow()->Handle;
 fn GetShellWindow()->Handle;
 fn GetWindowThreadProcessId(hwnd:Handle,pid:*mut u32)->u32;
 fn GetWindowTextLengthW(hwnd:Handle)->i32;
 fn IsWindowVisible(hwnd:Handle)->i32;
 fn IsIconic(hwnd:Handle)->i32;
 fn GetWindowRect(hwnd:Handle,r:*mut Rect)->i32;
 fn GetWindowDisplayAffinity(hwnd:Handle,affinity:*mut u32)->i32;
 fn PrintWindow(hwnd:Handle,dc:Handle,flags:u32)->i32;
 fn OpenClipboard(hwnd:Handle)->i32;
 fn EmptyClipboard()->i32;
 fn SetClipboardData(format:u32,memory:Handle)->Handle;
 fn CloseClipboard()->i32;
}
#[link(name="gdi32")]
extern "system" {
 fn CreateCompatibleDC(dc:Handle)->Handle;
 fn DeleteDC(dc:Handle)->i32;
 fn CreateDIBSection(dc:Handle,info:*const BitmapInfoHeader,usage:u32,bits:*mut *mut c_void,section:Handle,offset:u32)->Handle;
 fn SelectObject(dc:Handle,obj:Handle)->Handle;
 fn DeleteObject(obj:Handle)->i32;
 fn GdiFlush()->i32;
}
#[link(name="kernel32")]
extern "system" {
 fn GlobalAlloc(flags:u32,size:usize)->Handle;
 fn GlobalLock(memory:Handle)->*mut c_void;
 fn GlobalUnlock(memory:Handle)->i32;
 fn GlobalFree(memory:Handle)->Handle;
}
static LAST:Mutex<Option<(Handle,u32)>>=Mutex::new(None);
static CAPTURING:AtomicBool=AtomicBool::new(false);
fn eligible(hwnd:Handle)->Option<u32>{
 unsafe{
  let mut pid=0;
  if hwnd==0||hwnd==GetShellWindow()||IsWindowVisible(hwnd)==0||IsIconic(hwnd)!=0||GetWindowTextLengthW(hwnd)<=0||GetWindowThreadProcessId(hwnd,&mut pid)==0||pid==0||pid==std::process::id(){None}else{Some(pid)}
 }
}
pub fn start_tracking(){
 thread::spawn(||loop{
  let hwnd=unsafe{GetForegroundWindow()};
  if let Some(pid)=eligible(hwnd){if let Ok(mut last)=LAST.lock(){*last=Some((hwnd,pid));}}
  thread::sleep(Duration::from_millis(100));
 });
}
struct CaptureGuard;
impl Drop for CaptureGuard{fn drop(&mut self){CAPTURING.store(false,Ordering::Release);}}
struct Surface{dc:Handle,bitmap:Handle,previous:Handle}
impl Drop for Surface{
 fn drop(&mut self){unsafe{
  if self.previous!=0&&self.previous!=-1{SelectObject(self.dc,self.previous);}
  if self.bitmap!=0{DeleteObject(self.bitmap);}
  if self.dc!=0{DeleteDC(self.dc);}
 }}
}
struct ClipboardMemory(Handle);
impl Drop for ClipboardMemory{fn drop(&mut self){if self.0!=0{unsafe{GlobalFree(self.0);}}}}
struct Clipboard;
impl Drop for Clipboard{fn drop(&mut self){unsafe{CloseClipboard();}}}
fn put_clipboard(owner:Handle,header:&BitmapInfoHeader,pixels:&[u8])->Result<(),String>{
 unsafe{
  let header_size=size_of::<BitmapInfoHeader>();
  let mut mem=ClipboardMemory(GlobalAlloc(2,header_size+pixels.len()));
  if mem.0==0{return Err("Could not allocate screenshot clipboard memory".into());}
  let dst=GlobalLock(mem.0).cast::<u8>();
  if dst.is_null(){return Err("Could not lock screenshot memory".into());}
  ptr::copy_nonoverlapping((header as *const BitmapInfoHeader).cast::<u8>(),dst,header_size);
  ptr::copy_nonoverlapping(pixels.as_ptr(),dst.add(header_size),pixels.len());
  GlobalUnlock(mem.0);
  let mut opened=false;
  for _ in 0..10{if OpenClipboard(owner)!=0{opened=true;break;}thread::sleep(Duration::from_millis(25));}
  if !opened{return Err("Clipboard is busy; try again".into());}
  let _close=Clipboard;
  if EmptyClipboard()==0{return Err("Could not empty clipboard".into());}
  if SetClipboardData(8,mem.0)==0{return Err("Could not copy window image".into());}
  // Clipboard owns the allocated DIB after successful transfer.
  mem.0=0;
  Ok(())
 }
}
pub fn capture(owner:Handle)->Result<String,String>{
 if CAPTURING.swap(true,Ordering::AcqRel){return Err("A window capture is already running".into());}
 let _guard=CaptureGuard;
 let (hwnd,pid)=LAST.lock().map_err(|e|e.to_string())?.ok_or("Click the window you want to capture, then click Capture window.")?;
 if eligible(hwnd)!=Some(pid){return Err("The last active window is no longer available. Select it again.".into());}
 unsafe{
  let mut affinity=0;
  if GetWindowDisplayAffinity(hwnd,&mut affinity)!=0&&affinity!=0{return Err("This window does not permit screen capture".into());}
  let mut r=Rect::default();
  if GetWindowRect(hwnd,&mut r)==0{return Err("Could not read window bounds".into());}
  let w=r.right.saturating_sub(r.left);let h=r.bottom.saturating_sub(r.top);
  if w<=0||h<=0||w>8192||h>8192||i64::from(w)*i64::from(h)>24_000_000{return Err("Unsupported window dimensions".into());}
  let bytes=w as usize*h as usize*4;
  let info=BitmapInfoHeader{size:size_of::<BitmapInfoHeader>() as u32,width:w,height:h,planes:1,bit_count:32,compression:0,size_image:bytes as u32,x_pixels:0,y_pixels:0,colors_used:0,colors_important:0};
  let dc=CreateCompatibleDC(0);
  if dc==0{return Err("Could not create a window capture surface".into());}
  let mut surface=Surface{dc,bitmap:0,previous:0};
  let mut bits=ptr::null_mut();
  surface.bitmap=CreateDIBSection(dc,&info,0,&mut bits,0,0);
  if surface.bitmap==0||bits.is_null(){return Err("Could not allocate window bitmap".into());}
  surface.previous=SelectObject(dc,surface.bitmap);
  if surface.previous==0||surface.previous==-1{return Err("Could not select window bitmap".into());}
  ptr::write_bytes(bits.cast::<u8>(),0,bytes);
  // Render the selected HWND only, not the surrounding desktop. This may
  // fail or return a blank image for some GPU-rendered/protected windows.
  if PrintWindow(hwnd,dc,2)==0&&PrintWindow(hwnd,dc,0)==0{return Err("Windows could not render this window. Use region capture instead.".into());}
  GdiFlush();
  let pixels=std::slice::from_raw_parts_mut(bits.cast::<u8>(),bytes);
  if pixels.chunks_exact(4).all(|p|p[0]==0&&p[1]==0&&p[2]==0){return Err("Window returned a blank image. Use region capture instead.".into());}
  for p in pixels.chunks_exact_mut(4){p[3]=255;}
  put_clipboard(owner,&info,pixels)?;
  Ok("Window copied — paste into the chat with Ctrl+V.".into())
 }
}
