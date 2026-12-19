//! Optional documentation renderer. Uses only synthetic data and offline mode.
use crate::{app::{App, Source}, device, host, model::{Action, Macro}, motion, sound::Music};
use std::path::Path;

fn snapshot(name: &str) {
    let path = format!("target/gallery/{name}.png");
    let wide: Vec<u16> = format!("{path}\0").encode_utf16().collect();
    unsafe { host::snapshot(wide.as_ptr()) };
    assert!(Path::new(&path).is_file());
}

fn label(x: f32, w: f32, size: i32, color: u32, text: &str) {
    unsafe { host::label(x, 0., w, 80., size, 4, color, text.as_ptr(), text.len() as i32) }
}

#[test]
#[ignore = "Offline documentation renderer, run via tools/gallery.ps1"]
fn render_docs() {
    std::fs::create_dir_all("target/gallery").unwrap();
    unsafe {
        host::host(2);
        host::start_frame(0x101217);
        for (i,h) in [14., 26., 38., 21., 12.].into_iter().enumerate() {
            host::r#box(20. + 7. * i as f32, 40. - h/2., 4.5, h, 2., 0x83ead3);
        }
    }
    label(70., 175., 28, 0xf2f5fc, "Luma 82");
    label(248., 480., 19, 0xa0adbf, "AJAZZ AK820    /    White backlight");
    label(814., 340., 19, 0x83ead3, "Double beat   ·   120 BPM test");
    snapshot("header");
    let mut a = App::new(true, false);
    a.c.ru = false;
    a.c.dark = true;
    a.tick = 1440;
    a.page = 1;
    a.c.q().mode = device::MODES[3];
    a.draw();
    snapshot("lighting");
    a.page = 2;
    a.c.dark = false;
    a.draw();
    snapshot("keys");
    a.page = 3;
    a.c.macros.push(Macro {
        title: "Double tap".into(),
        repeat: 1,
        steps: [(false,0), (true,50), (false,120), (true,50)].into_iter()
            .map(|(up, ms)| Action {code: 44, up, ms}).collect(),
    });
    a.step = 2;
    a.draw();
    snapshot("macros");
    a.page = 5;
    a.c.dark = true;
    a.draw();
    snapshot("automation");
    a.page = 4;
    a.c.stats = true;
    for (i, n) in [(26,140), (4,90), (22,66), (7,108), (44,116), (225,57),
                    (20,24), (8,44), (21,23), (43,16), (9,38), (6,20), (224,30)] {
        a.seen[i] = true;
        a.counts[i] = n;
    }
    a.last = 26;
    a.interval = 156;
    a.selected = 26;
    a.draw();
    snapshot("tester");
    a.src = Source::Test;
    a.c.q().music = Music::preset(2);
    let mut engine = motion::Motion::default();
    // Two cycles at 25 Hz. The first fills the six-second graph before capture.
    for i in 0..400 {
        a.tick = i * 40;
        a.frame = motion::beat(a.tick);
        a.amp = engine.step(a.c.p().music, &a.frame, 0.04);
        a.trace.push(a.tick, a.amp.round() as u8, a.pattern(), a.frame.attacks);
        if i >= 200 {
            a.page = 0;
            a.draw();
            snapshot(&format!("signal{:03}", i - 200));
            a.page = 1;
            a.draw();
            snapshot(&format!("board{:03}", i - 200));
        }
    }
    a.quit();
    unsafe { host::finish() }
}
