use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
#[derive(Default, Copy, Clone)]
#[repr(C)]
pub struct Event {
    pub kind: i32,
    pub x: i32,
    pub y: i32,
    pub ms: u64,
}
extern "C" {
    pub fn host(how: i32) -> i32;
    pub fn tray_ready() -> i32;
    pub fn notify_running() -> i32;
    pub fn start_frame(c: u32);
    pub fn present();
    pub fn finish();
    pub fn line(x: f32, y: f32, u: f32, v: f32, width: f32, c: u32);
    pub fn label(
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        size: i32,
        style: i32,
        c: u32,
        text: *const u8,
        n: i32,
    );
    pub fn snapshot(path: *const u16);
    pub fn r#box(x: f32, y: f32, w: f32, h: f32, r: f32, c: u32);
    pub fn appearance(ru: i32, dark: i32);
    pub fn raw_mode(mode: i32) -> i32;
    pub fn media(win: i32, mute: i32, down: i32, up: i32) -> i32;
    pub fn next_event(ev: *mut Event, wait: i32) -> i32;
    pub fn dialog(save: i32, path: *mut u16) -> i32;
    pub fn autorun(value: i32) -> i32;
    fn foreground(path: *mut u16) -> i32;
    pub fn hour() -> i32;
    pub fn idle_ms() -> u32;
    pub fn load_cpu() -> i32;
    pub fn temperature() -> i32;
}
fn path(p: &[u16]) -> PathBuf {
    PathBuf::from(OsString::from_wide(
        &p[..p.iter().position(|v| *v == 0).unwrap_or(p.len())],
    ))
}
pub fn pick(export: bool) -> Option<PathBuf> {
    let mut buf = [0; 1024];
    if unsafe { dialog(export as i32, buf.as_mut_ptr()) } == 0 {
        None
    } else {
        Some(path(&buf))
    }
}
pub fn active() -> Option<String> {
    let mut buf = [0; 1024];
    if unsafe { foreground(buf.as_mut_ptr()) } == 0 {
        return None;
    }
    Some(path(&buf).file_name()?.to_string_lossy().to_lowercase())
}
