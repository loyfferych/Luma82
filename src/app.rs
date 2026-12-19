use crate::{
    device::{self, Device, Job, Packet, Reply},
    host::*,
    layout::{self, Key},
    model::*,
    motion::{Motion, Trace, PERIOD},
    sound::{Frame, Sound},
};
use std::{collections::VecDeque, fs, time::Instant};
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Source {
    Board,
    Audio,
    Curve,
    Cpu,
    Temp,
    Test,
}
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub id: i32,
}
impl Hit {
    pub fn has(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}
pub struct App {
    pub c: Config,
    pub keys: Vec<Key>,
    pub page: i32,
    pub online: bool,
    pub code: i32,
    pub sent: u64,
    pub last_us: u64,
    pub src: Source,
    pub frame: Frame,
    pub amp: f32,
    pub trace: Trace,
    motion: Motion,
    pub confirmed: Option<Packet>,
    pub draws: u32,
    pub batch_size: usize,
    pub busy: usize,
    pub message: String,
    pub tick: u64,
    pub visible: bool,
    pub redraw: bool,
    pub hits: Vec<Hit>,
    pub mouse: (i32, i32),
    pub hovered: i32,
    pub selected: u8,
    pub target: u8,
    pub picking: bool,
    pub mods: u8,
    pub m: usize,
    pub step: usize,
    pub record: bool,
    pub fixed: u16,
    pub counts: [u64; 256],
    pub down: [bool; 256],
    pub seen: [bool; 256],
    pub last: u8,
    pub interval: u64,
    pub press: u64,
    pub cpu: i32,
    pub temp: i32,
    pub test_start: u64,
    resume_audio: bool,
    pub flash: u64,
    pub dim: bool,
    pub asleep: bool,
    pub boot: bool,
    pub prompt: i32,
    pub field: String,
    pub log: VecDeque<String>,
    pub tab_time: u64,
    pub initiated: bool,
    dev: Device,
    sound: Option<Sound>,
    start: Instant,
    next_slow: u64,
    next_draw: u64,
    next_usb: u64,
    prev: u64,
    last_packet: Option<Packet>,
    last_send: u64,
    waiting: bool,
    search: bool,
    drag: Option<Hit>,
    dirty: u64,
    stat_dirty: u64,
    message_end: u64,
    base: usize,
    last_ms: u64,
    rec_time: u64,
    action_time: u64,
    raw: i32,
    guard: [i32; 4],
    offline_lab: bool,
}
impl App {
    pub fn tr<'a>(&self, a: &'a str, b: &'a str) -> &'a str {
        if self.c.ru {
            a
        } else {
            b
        }
    }
    pub fn new(lab: bool, hidden: bool) -> Self {
        let dir = dir();
        let path = dir.join("settings.json");
        let mut corrupt = false;
        let c = if !lab && path.exists() {
            read(&path).unwrap_or_else(|_| {
                corrupt = true;
                read(&dir.join("previous.json")).unwrap_or_default()
            })
        } else {
            Config::default()
        };
        if !lab && path.exists() && !corrupt {
            let _ = fs::copy(&path, dir.join("previous.json"));
        }
        if corrupt {
            let _ = fs::copy(&path, dir.join("invalid.json"));
        }
        let mut counts = [0; 256];
        if !lab {
            if let Ok(s) = fs::read_to_string(dir.join("counts.txt")) {
                for (v, x) in counts.iter_mut().zip(s.split_whitespace()) {
                    *v = x.parse().unwrap_or(0u64).min(1_000_000_000_000)
                }
            }
        }
        let base = c.index;
        let mut a = Self {
            c,
            keys: layout::keys(),
            page: 0,
            online: false,
            code: -1,
            sent: 0,
            last_us: 0,
            src: Source::Board,
            frame: Frame::default(),
            amp: 0.,
            trace: Trace::default(),
            motion: Motion::default(),
            confirmed: None,
            draws: 0,
            batch_size: 0,
            busy: 0,
            message: String::new(),
            tick: 0,
            visible: !hidden,
            redraw: true,
            hits: vec![],
            mouse: (-1, -1),
            hovered: 0,
            selected: 4,
            target: 6,
            picking: false,
            mods: 0,
            m: 0,
            step: 0,
            record: false,
            fixed: 0,
            counts,
            down: [false; 256],
            seen: [false; 256],
            last: 0,
            interval: 0,
            press: 0,
            cpu: -1,
            temp: -1,
            test_start: 0,
            resume_audio: false,
            flash: 0,
            dim: false,
            asleep: false,
            boot: unsafe { autorun(-1) != 0 },
            prompt: 0,
            field: String::new(),
            log: VecDeque::new(),
            tab_time: 0,
            initiated: false,
            dev: Device::start(),
            sound: None,
            start: Instant::now(),
            next_slow: 0,
            next_draw: 0,
            next_usb: 0,
            prev: 0,
            last_packet: None,
            last_send: 0,
            waiting: false,
            search: false,
            drag: None,
            dirty: 0,
            stat_dirty: 0,
            message_end: 0,
            base,
            last_ms: 0,
            rec_time: 0,
            action_time: 0,
            raw: 0,
            guard: [0; 4],
            offline_lab: lab,
        };
        if corrupt {
            a.say(
                "Повреждённый файл сохранён отдельно",
                "Damaged settings saved separately",
            )
        }
        if !lab {
            a.find();
            a.system()
        }
        a
    }
    fn find(&mut self) {
        if self.busy == 0
            && !self.search
            && !self.offline_lab
            && self.dev.tx.try_send(Job::Find).is_ok()
        {
            self.search = true;
            self.redraw = true
        }
    }
    pub fn say(&mut self, ru: &str, en: &str) {
        self.note(self.tr(ru, en).to_string())
    }
    fn note(&mut self, s: String) {
        self.message = s.clone();
        self.message_end = self.tick + 4600;
        self.redraw = true;
        self.log.push_front(s);
        self.log.truncate(6);
    }
    fn system(&mut self) {
        if self.offline_lab {
            return;
        }
        unsafe {
            appearance(self.c.ru as i32, self.c.dark as i32);
        }
        let raw = if self.c.stats {
            2
        } else if self.visible && (self.page == 4 || self.record || self.picking || self.page == 1)
        {
            1
        } else {
            0
        };
        if raw != self.raw {
            self.down.fill(false);
            if unsafe { raw_mode(raw) } != 0 {
                self.raw = raw
            } else {
                self.say("Нет доступа к Raw Input", "Raw Input unavailable")
            }
        }
        let p = self.c.p();
        let [a, b, c] = p.knob;
        let mode = if self.online {
            [p.game as i32, a as i32, b as i32, c as i32]
        } else {
            [0; 4]
        };
        if self.guard != mode {
            if unsafe { media(mode[0], mode[1], mode[2], mode[3]) } == 0 {
                self.say(
                    "Windows не разрешила перехват медиаклавиш",
                    "Media controls unavailable",
                )
            } else {
                self.guard = mode
            }
        }
    }
    fn save(&mut self) {
        if self.offline_lab {
            return;
        }
        let mut data = self.c.clone();
        data.index = self.base.min(data.profiles.len() - 1);
        if !save(&dir().join("settings.json"), &data.encode()) {
            self.say(
                "Не удалось сохранить файл рядом с EXE",
                "Cannot save settings next to EXE",
            )
        }
        self.dirty = 0
    }
    fn save_counts(&mut self) {
        if !self.offline_lab
            && !save(
                &dir().join("counts.txt"),
                &self
                    .counts
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(" "),
            )
        {
            self.say("Ошибка записи статистики", "Cannot save statistics")
        }
        self.stat_dirty = 0;
    }
    fn change(&mut self) {
        self.dirty = self.tick + 400;
        self.redraw = true
    }
    fn choose(&mut self, index: usize, manual: bool) {
        if index >= self.c.profiles.len() {
            return;
        }
        if manual {
            self.base = index
        }
        self.c.index = index;
        self.system();
        self.change();
        self.initiated = true;
        if self.c.notify {
            self.flash = self.tick + 700
        }
    }
    fn run(&mut self, src: Source) {
        let previous = self.src;
        self.src = if previous == Source::Test && src == Source::Test && self.resume_audio {
            Source::Audio
        } else if previous == src && src != Source::Board {
            Source::Board
        } else {
            src
        };
        self.resume_audio = previous == Source::Audio && self.src == Source::Test;
        self.test_start = self.tick;
        self.trace = Trace::default();
        self.motion = Motion::default();
        self.prev = self.tick.saturating_sub(PERIOD);
        self.initiated = true;
        self.amp = 0.;
        self.frame = Frame::default();
        self.sync_audio();
        self.redraw = true;
        self.next_usb = if src == Source::Board {
            0
        } else {
            self.last_send + PERIOD
        };
        self.next_slow = 0;
    }
    fn sync_audio(&mut self) {
        let on = self.src == Source::Audio && !self.asleep && !self.offline_lab;
        if on && self.sound.is_none() {
            self.sound = Some(Sound::start())
        }
        if !on {
            self.sound = None
        }
    }
    fn slow(&mut self) {
        self.next_slow = self.tick + 750;
        if self.c.auto && self.busy == 0 && self.prompt == 0 && !self.record {
            if let Some(exe) = active() {
                let i = self
                    .c
                    .profiles
                    .iter()
                    .position(|p| !p.app.trim().is_empty() && p.app.trim().to_lowercase() == exe)
                    .unwrap_or(self.base);
                if i != self.c.index {
                    self.choose(i, false)
                }
            }
        }
        let asleep = self.c.idle != 0 && unsafe { idle_ms() } / 60000 >= self.c.idle as u32;
        let dim = self.c.dim(unsafe { hour() } as u8);
        if asleep != self.asleep || dim != self.dim {
            self.asleep = asleep;
            self.dim = dim;
            self.initiated = true;
            self.sync_audio();
            self.redraw = true
        }
        if matches!(self.src, Source::Cpu | Source::Temp) {
            self.next_usb = 0
        }
        if self.src == Source::Cpu || self.visible && self.page == 5 {
            self.cpu = unsafe { load_cpu() };
            self.redraw = true
        }
        if self.src == Source::Temp || self.visible && self.page == 5 {
            self.temp = unsafe { temperature() };
            self.redraw = true
        }
        if matches!(self.src, Source::Cpu | Source::Temp)
            && self.visible
            && matches!(self.page, 0 | 1)
        {
            self.redraw = true
        }
        if self.src == Source::Temp && self.temp < 0 {
            self.run(Source::Board);
            self.say("Нет показаний Core Temp", "Core Temp data unavailable")
        }
        if self.visible && self.page == 7 {
            self.redraw = true
        }
    }
    pub fn pattern(&self) -> u8 {
        if self.src == Source::Test {
            1 + (((self.tick - self.test_start) / 4000) % 2) as u8
        } else if self.src == Source::Audio {
            self.motion.pattern(self.c.p().music)
        } else {
            self.c.p().music.pattern.min(2)
        }
    }
    fn wanted(&mut self) -> Option<Packet> {
        if self.asleep {
            return Some(device::music(1, 0));
        }
        if self.src == Source::Board && self.drag.is_some_and(|h| matches!(h.id, 5003 | 5004)) {
            return None;
        }
        if self.tick < self.flash {
            let a = ((self.flash - self.tick) as f32 / 700. * std::f32::consts::PI).sin();
            return Some(device::music(1, (a * 230.) as u8));
        }
        if self.src == Source::Test && self.tick >= self.test_start + 8000 {
            self.run(Source::Test);
            if self.src == Source::Audio {
                return None;
            }
        }
        let t = self.tick as f32 / 1000.;
        let dt = (self.tick - self.prev) as f32 / 1000.;
        self.prev = self.tick;
        let p = self.c.p();
        self.amp = match self.src {
            Source::Board => {
                return if self.initiated || self.dim {
                    Some(device::light(
                        p.mode,
                        if self.dim { 1 } else { p.bright },
                        p.speed,
                    ))
                } else {
                    None
                }
            }
            Source::Curve => p.luma(t) as f32,
            Source::Cpu => self.cpu.max(0) as f32 * 2.55,
            Source::Temp => ((self.temp - 30) as f32 * 4.25).clamp(0., 255.),
            Source::Test => {
                self.frame = crate::motion::beat(self.tick - self.test_start);
                self.motion.step(
                    p.music,
                    &self.frame,
                    if dt > 0. { dt } else { PERIOD as f32 / 1000. },
                )
            }
            Source::Audio => {
                if let Some(s) = self.sound.as_ref() {
                    self.frame = s.get()
                }
                self.motion.step(p.music, &self.frame, dt)
            }
        };
        Some(device::music(
            self.pattern(),
            (self.amp * if self.dim { 0.25 } else { 1. }).round() as u8,
        ))
    }
    fn handle_usb(&mut self) {
        while let Ok(r) = self.dev.rx.try_recv() {
            match r {
                Reply::Found(e, f) => {
                    self.online = e == 0;
                    self.search = false;
                    self.next_usb = 0;
                    self.code = e;
                    self.last_packet = None;
                    self.confirmed = None;
                    self.system();
                    if e == 0 {
                        self.log.push_front(format!(
                            "USB   1A2C:9605   /   {:02X}.{:02X}   /   FF01:0001",
                            f[1], f[2]
                        ));
                        self.log.truncate(6)
                    }
                }
                Reply::Progress(n) => self.busy = n + 1,
                Reply::Done(e) => {
                    self.busy = 0;
                    self.code = e;
                    self.online = e == 0;
                    self.system();
                    if e == 0 {
                        self.say("Команды приняты Windows", "Commands accepted by Windows")
                    } else {
                        self.say(
                            "Запись прервана. Проверь подключение",
                            "Write interrupted. Check the connection",
                        )
                    }
                }
                Reply::Sent(e, us) => {
                    self.waiting = false;
                    self.code = e;
                    self.last_us = us;
                    if e == 0 {
                        self.confirmed = self.last_packet;
                        self.sent += 1;
                        if self.src == Source::Board && self.tick >= self.flash {
                            self.redraw = true
                        }
                        continue;
                    }
                    self.online = false;
                    self.system();
                    self.say("Ошибка HID. Запись остановлена", "HID error. Output paused")
                }
            }
            self.redraw = true;
        }
    }
    pub fn service(&mut self) {
        self.tick = self.start.elapsed().as_millis() as u64;
        self.handle_usb();
        if self.action_time != 0 && self.tick >= self.action_time {
            self.action_time = 0;
            self.find()
        }
        if self.tick >= self.next_slow {
            self.slow()
        }
        if self.dirty != 0 && self.tick >= self.dirty {
            self.save()
        }
        if self.stat_dirty != 0 && self.tick >= self.stat_dirty {
            self.save_counts()
        }
        if self.tick >= self.message_end && !self.message.is_empty() {
            self.message.clear();
            self.redraw = true
        }
        // A single pending USB frame bounds latency when the device is slow.
        if self.tick >= self.next_usb && self.busy == 0 {
            self.next_usb = self.tick + PERIOD;
            if let Some(p) = self.wanted() {
                let stream = p[1] == 0x23;
                let live = matches!(self.src, Source::Audio | Source::Test) && stream && p[6] > 0;
                let due = match self.last_packet {
                    Some(b) if live && b[1] == 0x23 => {
                        b[5] != p[5]
                            || p[6].abs_diff(b[6]) >= 2
                            || self.tick >= self.last_send + 2 * PERIOD
                    }
                    Some(b) if b == p => stream && p[6] > 0 && self.tick >= self.last_send + 450,
                    Some(b)
                        if stream
                            && b[1] == 0x23
                            && p[5] == b[5]
                            && p[6] > 0
                            && p[6].abs_diff(b[6]) < 3 =>
                    {
                        self.tick >= self.last_send + 110
                    }
                    _ => true,
                };
                if self.online
                    && !self.search
                    && !self.waiting
                    && due
                    && (!stream
                        || self.last_packet.is_none()
                        || self.tick >= self.last_send + PERIOD)
                    && self.dev.tx.try_send(Job::Write(p)).is_ok()
                {
                    self.last_packet = Some(p);
                    self.last_send = self.tick;
                    self.waiting = true;
                }
            }
        }
        if matches!(self.src, Source::Audio | Source::Test) {
            let pair = if self.online {
                self.confirmed
                    .filter(|p| p[1] == 0x23)
                    .map(|p| (p[5], p[6]))
            } else {
                Some((
                    self.pattern(),
                    if self.asleep {
                        0
                    } else {
                        (self.amp * if self.dim { 0.25 } else { 1. }).round() as u8
                    },
                ))
            };
            if let Some((shape, level)) = pair {
                self.trace.push(self.tick, level, shape, self.frame.attacks)
            }
        }
        if self.visible && (self.redraw || self.tick >= self.next_draw && self.animating()) {
            self.next_draw = self.tick + 40;
            self.redraw = false;
            self.draw();
            self.draws += 1;
        }
    }
    fn animating(&self) -> bool {
        self.tick < self.tab_time + 180
            || self.tick < self.flash + 120
            || self.tick < self.press + 550
            || self.visible
                && !self.asleep
                && (matches!(self.page, 0 | 1)
                    && matches!(self.src, Source::Audio | Source::Curve | Source::Test)
                    || self.page == 5 && self.src == Source::Curve
                    || self.page == 1
                        && self.src == Source::Board
                        && !matches!(self.c.p().mode, 1 | 10))
    }
    pub fn wait_ms(&self) -> i32 {
        let mut next = self.tick + 60000;
        if self.c.auto
            || self.c.idle != 0
            || self.c.night
            || matches!(self.src, Source::Cpu | Source::Temp)
            || self.visible && matches!(self.page, 5 | 7)
        {
            next = next.min(self.next_slow)
        }
        if self.visible && self.animating() {
            next = next.min(self.next_draw)
        }
        let pending = if self.asleep {
            self.online && self.last_packet != Some(device::music(1, 0))
        } else if self.tick < self.flash {
            true
        } else {
            match self.src {
                Source::Board => {
                    self.initiated
                        && self.online
                        && self.last_packet
                            != Some(device::light(
                                self.c.p().mode,
                                if self.dim { 1 } else { self.c.p().bright },
                                self.c.p().speed,
                            ))
                }
                Source::Temp | Source::Cpu => false,
                _ => true,
            }
        };
        if pending && self.busy == 0 {
            next = next.min(self.next_usb)
        }
        for t in [
            self.dirty,
            self.stat_dirty,
            self.action_time,
            self.message_end,
        ] {
            if t > self.tick {
                next = next.min(t)
            }
        }
        if self.waiting || self.busy != 0 || self.search {
            next = next.min(self.tick + 15)
        }
        next.saturating_sub(self.start.elapsed().as_millis() as u64)
            .min(60000) as i32
    }
    fn key(&mut self, e: Event) {
        let Some(code) = self
            .keys
            .iter()
            .find(|k| k.scan as i32 == e.x && k.scan != 0)
            .map(|k| k.code)
        else {
            return;
        };
        let down = e.y != 0;
        let idx = code as usize;
        if self.down[idx] == down {
            return;
        }
        self.down[idx] = down;
        if down && self.c.stats {
            self.counts[idx] += 1;
            if self.stat_dirty == 0 {
                self.stat_dirty = self.tick + 15000
            }
        }
        if !self.visible || self.prompt != 0 || e.kind == 12 {
            return;
        }
        if self.record {
            let d = if self.fixed > 0 {
                self.fixed
            } else if self.rec_time > 0 {
                e.ms.saturating_sub(self.rec_time).clamp(10, 31000) as u16
            } else {
                10
            };
            self.rec_time = e.ms;
            if let Some(m) = self.c.macros.get_mut(self.m) {
                if m.steps.len() < 30 {
                    m.steps.push(Action {
                        code,
                        up: !down,
                        ms: d,
                    });
                    self.step = m.steps.len() - 1
                }
                if m.steps.len() == 30 {
                    self.record = false;
                    self.system()
                }
                self.change()
            }
            return;
        }
        if self.picking && down {
            self.target = code;
            self.picking = false;
            self.redraw = true;
            self.system()
        }
        if self.page == 4 || self.page == 1 {
            if down {
                self.interval = if self.last_ms != 0 {
                    e.ms.saturating_sub(self.last_ms)
                } else {
                    0
                };
                self.last_ms = e.ms;
                self.seen[idx] = true;
                self.last = code;
                self.press = self.tick;
            }
            self.redraw = true;
        }
    }
    fn stop_input(&mut self) {
        self.record = false;
        self.picking = false;
        if !self.c.stats {
            self.down.fill(false)
        }
        self.rec_time = 0;
        self.system()
    }
    pub fn event(&mut self, e: Event) -> bool {
        self.tick = self.start.elapsed().as_millis() as u64;
        match e.kind {
            1..=3 => {
                self.mouse = (e.x, e.y);
                let h = self.hits.iter().rev().find(|h| h.has(e.x, e.y)).copied();
                let hover = h.map_or(0, |h| h.id);
                if self.hovered != hover {
                    self.redraw = true;
                    self.hovered = hover
                }
                if e.kind == 2 {
                    if let Some(h) = h {
                        if self.busy == 0 && (5000..5100).contains(&h.id) {
                            self.drag = Some(h)
                        } else if self.busy == 0 {
                            self.click(h.id)
                        }
                    }
                }
                if let Some(h) = self.drag {
                    self.adjust(h, e.x, e.y, e.kind == 3)
                }
                if e.kind == 3 {
                    self.drag = None
                }
            }
            4 => {
                self.visible = e.x == 1;
                self.redraw = true;
                if !self.visible {
                    self.stop_input();
                    self.prompt = 0;
                    self.drag = None
                }
                self.system()
            }
            5 => self.redraw = true,
            6 | 12 => self.key(e),
            13 if self.busy == 0 => self.click(27),
            7 => self.action_time = self.tick + 450,
            8 => {
                self.stop_input();
                self.redraw = true;
            }
            9 => return false,
            10 => {
                if self.busy == 0 {
                    if e.x == 2 {
                        self.run(Source::Audio)
                    } else {
                        self.choose((self.c.index + 1) % self.c.profiles.len(), true)
                    }
                }
            }
            11 => {
                if self.prompt != 0 {
                    match e.x {
                        27 => self.prompt = 0,
                        13 => {
                            if matches!(self.prompt, 1..=3) {
                                self.confirm()
                            }
                        }
                        8 => {
                            self.field.pop();
                        }
                        _ => {
                            if self.prompt <= 3 && self.field.chars().count() < 48 {
                                if let Some(c) = char::from_u32(e.x as u32) {
                                    if !c.is_control() {
                                        self.field.push(c)
                                    }
                                }
                            }
                        }
                    }
                    self.redraw = true
                } else if e.x == 27 {
                    self.stop_input();
                    self.redraw = true
                }
            }
            _ => {}
        }
        true
    }
    pub fn quit(&mut self) {
        self.sound = None;
        if self.dirty != 0 {
            self.save()
        }
        if self.stat_dirty != 0 {
            self.save_counts()
        }
        let p = self.c.p();
        let restore =
            if self.online && self.last_packet.is_some_and(|x| x[1] == 0x23) && self.busy == 0 {
                Some(device::light(p.mode, p.bright, p.speed))
            } else {
                None
            };
        self.dev.finish(restore)
    }
}

impl App {
    fn ask(&mut self, code: i32, text: String) {
        self.stop_input();
        self.field = text;
        self.prompt = code;
        self.redraw = true
    }
    fn batch(&mut self, packets: Vec<Packet>) {
        self.batch_size = packets.len();
        if self.online && !self.search && self.dev.tx.try_send(Job::Batch(packets)).is_ok() {
            self.busy = 1;
            self.initiated = false;
            self.src = Source::Board;
            self.sync_audio();
            self.last_packet = None;
        } else {
            self.say("Клавиатура недоступна", "Keyboard unavailable")
        }
    }
    fn backup(&mut self) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let ok = save(&dir().join(format!("backup-{now}.json")), &self.c.encode());
        if ok {
            self.say("Копия сохранена в LumaData", "Backup saved in LumaData")
        } else {
            self.say("Не удалось создать копию", "Backup failed")
        }
        ok
    }
    fn confirm(&mut self) {
        let x = self.prompt;
        self.prompt = 0;
        let s = self.field.trim().to_string();
        match x {
            1 if !s.is_empty() => self.c.q().title = s,
            2 => self.c.q().app = s,
            3 if !s.is_empty() && self.m < self.c.macros.len() => self.c.macros[self.m].title = s,
            4 => {
                if let Some(batch) = device::sync(&self.c) {
                    if self.backup() {
                        self.batch(batch)
                    }
                } else {
                    self.say(
                        "Проверь макросы. Каждую клавишу нужно отпустить",
                        "Check macros. Every press needs a release",
                    )
                }
            }
            5 => {
                if self.backup() {
                    self.batch(vec![device::factory()])
                }
            }
            6 => {
                self.counts = [0; 256];
                self.seen = [false; 256];
                self.save_counts()
            }
            7 => {
                if self.c.profiles.len() > 1 {
                    self.c.profiles.remove(self.c.index);
                    self.choose(0, true);
                }
            }
            8 => {
                if self.m < self.c.macros.len() {
                    self.c.remove_macro(self.m);
                    self.m = 0;
                    self.step = 0
                }
            }
            9 => {
                self.c.q().bindings.clear();
            }
            10 => {
                if let Some(path) = pick(false) {
                    match read(&path) {
                        Ok(mut cfg) => {
                            if self.backup() {
                                cfg.stats = self.c.stats;
                                cfg.auto = false;
                                self.base = cfg.index;
                                self.c = cfg;
                                self.m = 0;
                                self.step = 0;
                                let was_dynamic = self.src != Source::Board;
                                self.src = Source::Board;
                                self.sync_audio();
                                self.frame = Frame::default();
                                self.initiated = was_dynamic;
                                self.system();
                                self.say(
                                    "Профили загружены. Запись на устройство вручную",
                                    "Profiles loaded. Apply to the keyboard manually",
                                )
                            }
                        }
                        Err(_) => self.say("Некорректный файл настроек", "Invalid settings file"),
                    }
                }
            }
            _ => {}
        }
        self.change()
    }
    fn assign(&mut self, b: Bind) {
        let key = self.selected;
        if key == 223 {
            return;
        }
        let old = self.c.q().bindings.insert(key, b);
        let (s, m) = self.c.p().counts();
        if s > 12 || m > 12 {
            self.c.q().bindings.remove(&key);
            if let Some(old) = old {
                self.c.q().bindings.insert(key, old);
            }
            self.say(
                "Лимит профиля — 12 назначений каждого типа",
                "Limit of 12 assignments per group",
            )
        } else {
            self.say(
                "Сохранено в профиле. Для применения нажми «Записать»",
                "Saved in profile. Use Write keys to apply",
            )
        }
        self.change()
    }
    fn adjust(&mut self, h: Hit, x: i32, y: i32, end: bool) {
        let frac = ((x - h.x) as f32 / (h.w - 1) as f32).clamp(0., 1.);
        let val = |a: u16, b: u16| a + (frac * (b - a) as f32).round() as u16;
        let p = self.c.q();
        match h.id {
            5000 => p.music.gain = val(0, 100) as u8,
            5001 => {
                p.music.amount = val(0, 100) as u8;
                p.music.floor = p.music.floor.min(p.music.amount)
            }
            5011 => p.music.floor = (val(0, 100) as u8).min(p.music.amount),
            5002 => p.music.speed = val(0, 100) as u8,
            5003 | 5004 => {
                if h.id == 5003 {
                    p.bright = val(1, 5) as u8
                } else {
                    p.speed = val(1, 5) as u8
                }
                if end {
                    self.run(Source::Board)
                }
            }
            5005 => p.rate = val(1, 10) as u8,
            5006 => self.c.idle = val(0, 60) as u8,
            5007 => self.c.from = val(0, 23) as u8,
            5008 => self.c.until = val(0, 23) as u8,
            5009 => {
                if let Some(m) = self.c.macros.get_mut(self.m) {
                    m.repeat = val(1, 255) as u8
                }
            }
            5010 => {
                if let Some(a) = self
                    .c
                    .macros
                    .get_mut(self.m)
                    .and_then(|v| v.steps.get_mut(self.step))
                {
                    a.ms = val(1, 3100) * 10
                }
            }
            5020..=5031 => {
                let i = ((x - 251) / 32).clamp(0, 11) as usize;
                p.curve[i] = ((h.y + h.h - y) * 100 / h.h).clamp(0, 100) as u8;
            }
            _ => {}
        }
        self.change();
        self.next_slow = 0;
    }
    pub fn click(&mut self, id: i32) {
        if self.prompt != 0 && !matches!(id, 9000 | 9001) {
            return;
        }
        self.redraw = true;
        if id == 9000 {
            self.prompt = 0;
            return;
        }
        if id == 9001 {
            self.confirm();
            return;
        }
        if self.record && id != 63 {
            self.stop_input();
            return;
        }
        if self.picking && id != 50 && !(1000..=1255).contains(&id) {
            self.picking = false;
            self.system()
        }
        match id {
            1..=8 => {
                self.page = id - 1;
                self.tab_time = self.tick;
                self.stop_input();
                self.last = 0;
                self.last_ms = 0;
                self.interval = 0;
                self.next_slow = 0;
                return;
            }
            9 => self.choose((self.c.index + 1) % self.c.profiles.len(), true),
            10 => self.c.ru = !self.c.ru,
            11 => self.c.dark = !self.c.dark,
            12 => {
                self.find();
                return;
            }
            13 => {
                self.run(Source::Audio);
                return;
            }
            14 => {
                self.run(Source::Test);
                return;
            }
            15 => {
                self.run(Source::Board);
                return;
            }
            16 => self.c.q().music.pattern = 1,
            17 => self.c.q().music.pattern = 2,
            18 => {
                self.run(Source::Curve);
                return;
            }
            19 => {
                self.run(Source::Cpu);
                return;
            }
            20 => {
                if self.temp >= 0 || self.src == Source::Temp {
                    self.run(Source::Temp)
                } else {
                    self.say(
                        "Для температуры запусти Core Temp",
                        "Start Core Temp for CPU temperature",
                    )
                }
                return;
            }
            21 => {
                self.c.stats = !self.c.stats;
                if !self.c.stats {
                    self.save_counts()
                }
            }
            22 => self.ask(6, String::new()),
            23 => {
                self.last = 0;
                self.interval = 0;
                self.seen.fill(false);
                self.last_ms = 0;
                return;
            }
            24 => self.c.q().game = !self.c.p().game,
            25 => self.c.night = !self.c.night,
            26 => self.c.notify = !self.c.notify,
            27 => {
                self.flash = self.tick + 700;
                self.initiated = true;
                return;
            }
            28 => {
                self.c.auto = !self.c.auto;
                if !self.c.auto {
                    self.choose(self.base, true)
                }
            }
            29 => {
                if unsafe { autorun(!self.boot as i32) } == 0 {
                    self.say(
                        "Windows не разрешила изменить автозапуск",
                        "Cannot update Windows startup",
                    )
                }
                self.boot = unsafe { autorun(-1) != 0 };
                return;
            }
            30 => self.ask(1, self.c.p().title.clone()),
            31 => self.ask(2, self.c.p().app.clone()),
            32 | 33 => {
                if self.c.profiles.len() < 32 {
                    let name = format!("{:02}", self.c.profiles.len() + 1);
                    let mut p = if id == 33 {
                        self.c.p().clone()
                    } else {
                        Profile::new(&name)
                    };
                    p.app.clear();
                    p.title = name.clone();
                    self.c.profiles.push(p);
                    self.choose(self.c.profiles.len() - 1, true);
                    self.ask(1, name);
                } else {
                    self.say("Максимум 32 профиля", "Maximum 32 profiles")
                }
            }
            34 => self.ask(7, String::new()),
            35 => {
                self.backup();
                return;
            }
            36 => {
                if let Some(path) = pick(true) {
                    if save(&path, &self.c.encode()) {
                        self.say("Файл сохранён", "File saved")
                    } else {
                        self.say("Ошибка записи", "Export failed")
                    }
                }
                return;
            }
            37 => self.ask(10, String::new()),
            38 => self.ask(5, String::new()),
            39 => self.ask(4, String::new()),
            40..=43 => self.c.q().music.mode = (id - 40) as u8,
            77 | 78 => self.c.q().music.mode = (id - 73) as u8,
            79 => self.c.q().music.pattern = 3,
            80..=82 => {
                self.c.q().music = crate::sound::Music::preset((id - 80) as usize);
            }
            44..=46 => {
                let k = &mut self.c.q().knob[(id - 44) as usize];
                *k = (*k + 1) % 9;
            }
            47 => {
                self.c.q().bindings.remove(&self.selected);
            }
            48 => self.ask(9, String::new()),
            49 => {
                if self.mods != 0 {
                    self.assign(Bind::Combo(self.target, self.mods))
                } else if self.selected == self.target {
                    self.c.q().bindings.remove(&self.selected);
                } else {
                    self.assign(Bind::Key(self.target))
                }
            }
            50 => {
                self.picking = !self.picking;
                self.system();
                return;
            }
            51..=54 => {
                self.mods ^= 1 << (id - 51);
                return;
            }
            55 => {
                if self.m < self.c.macros.len() && !self.c.macros[self.m].steps.is_empty() {
                    self.assign(Bind::Sequence(self.m))
                } else {
                    self.say("Сначала запиши макрос", "Record a macro first")
                }
            }
            56 | 57 if !self.c.macros.is_empty() => {
                self.m = (self.m + if id == 56 { self.c.macros.len() - 1 } else { 1 })
                    % self.c.macros.len();
                self.step = 0;
                return;
            }
            58 | 59 => {
                let ext = [70, 71, 72, 73, 101, 168, 169, 170];
                let mut keys: Vec<u8> = self
                    .keys
                    .iter()
                    .map(|k| k.code)
                    .filter(|c| *c != 223)
                    .collect();
                keys.extend(ext);
                let i = keys.iter().position(|k| *k == self.target).unwrap_or(0);
                self.target = keys[(i + if id == 58 { keys.len() - 1 } else { 1 }) % keys.len()];
                return;
            }
            60 => {
                if self.c.macros.len() < 64 {
                    self.m = self.c.macros.len();
                    self.step = 0;
                    let title = format!("M{:02}", self.m + 1);
                    self.c.macros.push(Macro {
                        title: title.clone(),
                        repeat: 1,
                        steps: vec![],
                    });
                    self.ask(3, title)
                } else {
                    self.say("Максимум 64 макроса", "Maximum 64 macros")
                }
            }
            61 if self.m < self.c.macros.len() => self.ask(3, self.c.macros[self.m].title.clone()),
            62 => self.ask(8, String::new()),
            63 => {
                if let Some(m) = self.c.macros.get(self.m) {
                    if self.record {
                        self.stop_input()
                    } else if m.steps.len() < 30 {
                        self.record = true;
                        self.rec_time = 0;
                        self.system()
                    } else {
                        self.say("Достигнут лимит в 30 действий", "30 action limit reached")
                    }
                }
            }
            64 => {
                self.fixed = match self.fixed {
                    0 => 50,
                    50 => 100,
                    100 => 200,
                    _ => 0,
                };
                return;
            }
            65..=71 => {
                if let Some(m) = self.c.macros.get_mut(self.m) {
                    if id == 65 && self.step < m.steps.len() {
                        m.steps.remove(self.step);
                        self.step = self.step.saturating_sub(1)
                    }
                    if let Some(a) = m.steps.get_mut(self.step) {
                        match id {
                            66 => a.ms = a.ms.saturating_sub(10).max(10),
                            67 => a.ms = (a.ms + 10).min(31000),
                            68 => a.up = !a.up,
                            _ => {}
                        }
                    }
                    if id == 69 {
                        m.repeat = m.repeat.saturating_sub(1).max(1)
                    }
                    if id == 70 {
                        m.repeat = m.repeat.saturating_add(1)
                    }
                    if id == 71 {
                        if m.steps.len() <= 28 {
                            for up in [false, true] {
                                m.steps.push(Action {
                                    code: self.target,
                                    ms: 50,
                                    up,
                                })
                            }
                            self.step = m.steps.len() - 1
                        } else {
                            self.say(
                                "Для пары нужны два свободных действия",
                                "A pair requires two free actions",
                            )
                        }
                    }
                }
            }
            72 => {
                if let Some(v) = self.c.macros.get_mut(self.m) {
                    if let Some(a) = v.steps.get_mut(self.step) {
                        a.code = self.target
                    }
                }
            }
            73 => {
                self.page = 3;
                self.stop_input();
                return;
            }
            74 => {
                self.page = 2;
                self.stop_input();
                return;
            }
            75 => {
                self.log.clear();
                self.message.clear();
                return;
            }
            76 => {
                self.page = 5;
                self.next_slow = 0;
                self.stop_input();
                return;
            }
            100..=118 => {
                self.c.q().mode = device::MODES[(id - 100) as usize];
                self.run(Source::Board)
            }
            200..=231 => self.choose((id - 200) as usize, true),
            300..=329 => {
                if self
                    .c
                    .macros
                    .get(self.m)
                    .is_some_and(|m| m.steps.len() > (id - 300) as usize)
                {
                    self.step = (id - 300) as usize
                }
                return;
            }
            400..=411 => {
                let (c, m) = [
                    (6, 1),
                    (25, 1),
                    (27, 1),
                    (29, 1),
                    (22, 1),
                    (4, 1),
                    (41, 3),
                    (7, 8),
                    (21, 8),
                    (12, 8),
                    (43, 4),
                    (61, 4),
                ][(id - 400) as usize];
                self.target = c;
                self.mods = m;
                return;
            }
            1000..=1255 => {
                let c = (id - 1000) as u8;
                if self.page == 4 {
                    self.selected = c;
                    return;
                }
                if c == 223 {
                    self.say(
                        "Fn зарезервирована контроллером",
                        "Fn is reserved by the controller",
                    );
                    return;
                }
                if self.picking {
                    self.picking = false;
                    self.target = c;
                    self.system();
                    return;
                }
                if self.page == 1 {
                    self.last = c;
                    self.press = self.tick;
                    return;
                }
                self.selected = c;
                self.page = 2;
                self.mods = 0;
                self.stop_input();
                return;
            }
            _ => return,
        }
        self.system();
        self.change();
        self.next_slow = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn press(kind: i32, down: bool, ms: u64) -> Event {
        Event {
            kind,
            x: 30,
            y: down as i32,
            ms,
        }
    }
    #[test]
    fn local_counts_ignore_repeat_and_background_has_no_history() {
        let mut a = App::new(true, false);
        a.click(5);
        a.key(press(6, true, 105));
        a.key(press(6, false, 166));
        assert_eq!(a.counts[4], 0);
        a.click(21);
        for x in [
            press(6, true, 199),
            press(6, true, 222),
            press(6, false, 235),
            press(12, true, 300),
            press(12, false, 320),
        ] {
            a.key(x)
        }
        assert_eq!(a.counts[4], 2);
        assert_eq!(a.interval, 94);
        assert_eq!(a.last_ms, 199);
        assert!(!a.c.encode().contains("counts"));
        a.quit()
    }
    #[test]
    fn recorder_stops_on_focus_loss() {
        let mut a = App::new(true, false);
        for i in [4, 60, 9001, 63] {
            a.click(i)
        }
        for e in [
            press(6, true, 100),
            press(6, true, 140),
            press(6, false, 192),
        ] {
            a.key(e)
        }
        a.event(Event {
            kind: 8,
            ..Default::default()
        });
        a.key(press(6, true, 300));
        assert!(!a.record);
        let m = &a.c.macros[0];
        assert_eq!(m.steps.len(), 2);
        assert_eq!(m.steps[1].ms, 92);
        a.click(55);
        assert!(device::sync(&a.c).is_some());
        a.click(68);
        assert!(device::sync(&a.c).is_none());
        a.quit()
    }
    #[test]
    fn preview_transitions() {
        let mut a = App::new(true, false);
        assert!(a.wanted().is_none());
        a.click(14);
        let p = a.wanted().unwrap();
        assert!(p[6] > 0);
        assert_eq!(p, device::music(1, p[6]));
        a.tick = 4200;
        assert_eq!(a.wanted().unwrap()[5], 2);
        a.tick = 8020;
        assert_eq!(a.wanted(), Some(device::light(1, 5, 4)));
        assert_eq!(a.src, Source::Board);
        a.dim = true;
        assert_eq!(a.wanted(), Some(device::light(1, 1, 4)));
        a.asleep = true;
        assert_eq!(a.wanted(), Some(device::music(1, 0)));
        a.quit()
    }
    #[test]
    fn profile_bounds_and_rollback() {
        let mut a = App::new(true, false);
        for i in 4..17 {
            a.selected = i;
            a.assign(Bind::Key(43))
        }
        assert_eq!(a.c.p().counts(), (12, 0));
        a.click(33);
        a.click(9001);
        assert_eq!(a.c.profiles.len(), 4);
        a.click(34);
        a.click(9001);
        a.click(203);
        assert_eq!(a.c.index, 0);
        assert_eq!(a.base, 0);
        assert_eq!(a.c.p().counts(), (12, 0));
        a.quit()
    }
    #[test]
    fn hardware_settings_only_on_release() {
        let mut a = App::new(true, false);
        let h = Hit {
            x: 0,
            y: 0,
            w: 101,
            h: 10,
            id: 5003,
        };
        a.drag = Some(h);
        a.initiated = true;
        a.adjust(h, 20, 0, false);
        assert_eq!(a.wanted(), None);
        a.adjust(h, 50, 0, true);
        a.drag = None;
        assert_eq!(a.wanted(), Some(device::light(1, 3, 4)));
        a.quit()
    }
    #[test]
    fn all_music_modes_and_quiet_restore() {
        let mut a = App::new(true, true);
        a.click(13);
        assert!(a.sound.is_none());
        for id in [40, 41, 42, 43, 77, 78] {
            a.click(id);
            a.tick += 33;
            assert_eq!(a.wanted(), Some(device::music(1, 0)))
        }
        a.click(13);
        assert_eq!(a.src, Source::Board);
        assert_eq!(a.wanted(), Some(device::light(1, 5, 4)));
        a.quit()
    }
}

#[test]
fn selected_pattern_survives_mode_switch() {
    let mut a = App::new(true, false);
    a.click(17);
    a.click(13);
    for id in [40, 41, 42, 43, 77, 78] {
        a.click(id);
        a.tick += 36;
        assert_eq!(a.wanted().unwrap()[5], 2);
    }
    a.click(79);
    a.tick += 36;
    assert!((1..=2).contains(&a.wanted().unwrap()[5]));
    a.quit();
}

#[test]
fn rhythm_test_returns_to_music() {
    let mut a = App::new(true, false);
    a.click(13);
    a.click(14);
    for ms in (30..8000).step_by(37) {
        a.tick = ms;
        let p = a.wanted().unwrap();
        assert_eq!(p[5], if ms < 4000 { 1 } else { 2 });
    }
    a.tick = 8040;
    assert_eq!(a.wanted(), None);
    assert_eq!(a.src, Source::Audio);
    a.quit();
}
