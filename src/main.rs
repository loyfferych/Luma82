#![cfg_attr(not(test), windows_subsystem = "windows")]
mod app;
mod device;
mod host;
mod layout;
mod model;
mod motion;
mod sound;
mod ui;
use app::App;
use std::{
    fs,
    time::{Duration, Instant},
};
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--notify") => std::process::exit(if unsafe { host::notify_running() } != 0 {
            0
        } else {
            1
        }),
        Some("--render") => unsafe {
            host::host(2);
            let mut a = App::new(true, false);
            for j in 0..2 {
                a.c.dark = j == 0;
                a.c.ru = j == 0;
                for i in 0..8 {
                    a.page = i;
                    a.draw();
                    let s: Vec<u16> = format!("page{j}{i}.png\0").encode_utf16().collect();
                    host::snapshot(s.as_ptr());
                }
            }
            a.page = 3;
            a.c.ru = true;
            a.c.dark = true;
            for id in [60, 9001, 71, 59, 71, 59, 71, 70] {
                a.click(id)
            }
            a.draw();
            host::snapshot("editor.png\0".encode_utf16().collect::<Vec<_>>().as_ptr());
            a.quit();
            host::finish();
            return;
        },
        Some("--audio-check") => {
            let s = sound::Sound::start();
            let t = Instant::now();
            let mut peak = 0f32;
            let mut hi = 0f32;
            let mut lo = 0f32;
            while t.elapsed().as_secs() < 10 {
                std::thread::sleep(Duration::from_millis(40));
                let f = s.get();
                peak = peak.max(f.level);
                hi = hi.max(f.high);
                lo = lo.max(f.bass);
            }
            let f = s.get();
            let _=fs::write("audio-check.txt",format!("WASAPI {rate} Hz, HRESULT {error:08X}, blocks {blocks}, attacks {attacks}, peak {peak:.3}, bass {lo:.3}, high {hi:.3}",rate=f.rate,error=f.error,blocks=f.blocks,attacks=f.attacks));
            return;
        }
        _ => {}
    }
    let tray = args.iter().any(|a| a == "--tray");
    let check = args.iter().any(|a| a == "--check");
    let cycle = check && args.iter().any(|a| a == "--cycle");
    let mut markers = [0u64; 6];
    let mut min = [255u8; 6];
    let mut max = [0u8; 6];
    let mut previous = 0u64;
    let mut gallery = check && args.iter().any(|a| a == "--gallery");
    if unsafe { host::host(if check && tray { 3 } else { tray as i32 }) } == 0 {
        return;
    }
    let mut app = App::new(false, tray);
    let music = args.iter().any(|a| a == "--music");
    if music {
        app.click(13)
    }
    let mut ev = host::Event::default();
    let mut running = true;
    while running {
        app.service();
        if cycle {
            let stage = (app.tick / 3000).min(5) as usize;
            if app.c.p().music.mode != stage as u8 {
                app.c.q().music.mode = stage as u8;
                app.c.q().music.pattern = 1 + (stage / 2) as u8
            }
            markers[stage] = app.sent;
            if app.sent != previous {
                if let Some(packet) = app.confirmed {
                    min[stage] = min[stage].min(packet[6]);
                    max[stage] = max[stage].max(packet[6]);
                }
                previous = app.sent;
            }
        }
        if gallery && app.tick >= 13600 && (app.amp > 65. || app.tick > 16800) {
            app.draw();
            let name: Vec<u16> = "live.png\0".encode_utf16().collect();
            unsafe { host::snapshot(name.as_ptr()) }
            gallery = false;
        }
        if check && app.tick >= 18000 {
            break;
        }
        let wait = if check {
            app.wait_ms().min(500)
        } else {
            app.wait_ms()
        };
        if unsafe { host::next_event(&mut ev, wait) } != 0 {
            for n in 0..1024 {
                if !app.event(ev) {
                    running = false;
                    break;
                }
                if n == 1023 || unsafe { host::next_event(&mut ev, 0) } == 0 {
                    break;
                }
            }
        }
    }
    if check {
        let _=fs::write("host-check.txt",format!("online={} code={} usb_packets={} rate={} blocks={} error={} visible={} level={:.2} tray={} draws={} cumulative={markers:?} min={min:?} max={max:?} hits={}",app.online,app.code,app.sent,app.frame.rate,app.frame.blocks,app.frame.error,app.visible,app.amp,unsafe{host::tray_ready()},app.draws,app.frame.attacks));
    }
    app.quit();
    unsafe { host::finish() }
}

#[cfg(test)]
#[path = "../tools/gallery.rs"]
mod gallery;
