use crate::{app::*, device, host, layout::name, model::*};
use std::f32::consts::TAU;
type C = u32;
#[derive(Clone, Copy)]
struct Ink {
    bg: C,
    side: C,
    panel: C,
    button: C,
    hover: C,
    fg: C,
    dim: C,
    edge: C,
    pop: C,
    tint: C,
    alert: C,
}
fn scheme(dark: bool) -> Ink {
    if dark {
        Ink {
            bg: 0x101217,
            side: 0x161920,
            panel: 0x191d25,
            button: 0x242a34,
            hover: 0x343d49,
            fg: 0xf2f5fc,
            dim: 0xa0adbf,
            edge: 0x2a303b,
            pop: 0x83ead3,
            tint: 0x1d3839,
            alert: 0xffae88,
        }
    } else {
        Ink {
            bg: 0xeef1f6,
            side: 0xfafbfe,
            panel: 0xffffff,
            button: 0xeef2f6,
            hover: 0xdce5ee,
            fg: 0x1a232f,
            dim: 0x536279,
            edge: 0xdbe1ea,
            pop: 0x006f65,
            tint: 0xd9f4ed,
            alert: 0xa64122,
        }
    }
}
fn mix(a: C, b: C, f: f32) -> C {
    let f = f.clamp(0., 1.);
    let mut c = 0;
    for i in [0, 8, 16] {
        c |= ((((a >> i) & 255) as f32 * (1. - f) + ((b >> i) & 255) as f32 * f) as u32) << i
    }
    c
}
fn rect(x: i32, y: i32, w: i32, h: i32, r: i32, c: C) {
    unsafe { host::r#box(x as f32, y as f32, w as f32, h as f32, r as f32, c) }
}
fn stroke(x: i32, y: i32, u: i32, v: i32, w: f32, c: C) {
    unsafe { host::line(x as f32, y as f32, u as f32, v as f32, w, c) }
}
fn text(x: i32, y: i32, w: i32, h: i32, s: i32, style: i32, c: C, t: &str) {
    unsafe {
        host::label(
            x as f32,
            y as f32,
            w as f32,
            h as f32,
            s,
            style,
            c,
            t.as_ptr(),
            t.len() as i32,
        )
    }
}
fn icon(x: i32, y: i32, s: i32, c: C, ch: char) {
    text(x, y, s + 8, s + 8, s, 13, c, &ch.to_string())
}
fn card(x: i32, y: i32, w: i32, h: i32, p: Ink) {
    rect(x, y, w, h, 16, p.edge);
    rect(x + 1, y + 1, w - 2, h - 2, 15, p.panel)
}
fn mode_name(i: usize, ru: bool) -> &'static str {
    if ru {
        [
            "Статика",
            "Дыхание",
            "Мельница",
            "Волна",
            "Поток",
            "Перелив",
            "Капли",
            "Искры",
            "Касание",
            "След",
            "Круги",
            "Цветение",
            "Огни",
            "Вихрь",
            "Змейка",
            "Звёзды",
            "Каскад",
            "Диагональ",
            "Синус",
        ][i]
    } else {
        [
            "Static", "Breathe", "Windmill", "Wave", "Stream", "Flow", "Drops", "Sparkle", "Touch",
            "Trail", "Ripple", "Bloom", "Chase", "Vortex", "Snake", "Stars", "Cascade", "Diagonal",
            "Sine",
        ][i]
    }
}
fn fx(mode: u8, x: f32, y: f32, t: f32, d: f32, age: f32, c: u8) -> f32 {
    let a = x - 8.;
    let b = y - 3.;
    let r = a.hypot(b);
    let seed = c as f32 * 32.71;
    let wave = |x: f32| 0.5 + 0.5 * x.sin();
    let v = match mode {
        1 => 1.,
        3 => wave(t),
        4 => wave(b.atan2(a) * 4. - t * 1.6).powi(2),
        5 => wave(x * 0.52 - t),
        6 => wave(x * 0.75 - t * 2.).powi(4),
        7 => wave(x * 0.42 + t + y * 0.8),
        8 => wave(r * 1.6 - t * 2.).powi(3),
        9 => wave(seed + t * (seed.cos() + 1.6)).powi(9),
        10 => {
            if d < 0.1 {
                1. - age * 2.
            } else {
                0.
            }
        }
        11 => {
            if d < 0.1 {
                1. - age
            } else {
                wave(x - t * 2.).powi(14) * 0.45
            }
        }
        12 => 1. - (d - age * 10.).abs(),
        13 => wave(r * 0.8 - t * 2. + b.atan2(a) * 4.),
        14 => wave((x + y) * 2. - t * 3.).powi(2),
        15 => wave(b.atan2(a) * 3. + t * 2.),
        16 => wave((if y as i32 % 2 == 0 { x } else { -x }) * 0.4 + t).powi(3),
        17 => wave(seed + t * 1.6).powi(6),
        18 => wave(x * 0.65 + y.floor() * 1.8 - t * 2.).powi(6),
        19 => wave((x + y) * 0.64 - t * 2.),
        _ => 1. - ((x * 0.7 - t).sin() * 2.2 - b).abs() * 0.5,
    };
    v.clamp(0., 1.)
}
impl App {
    fn area(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32) {
        self.hits.push(Hit { x, y, w, h, id });
    }
    fn button(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, t: &str, kind: i32) {
        let p = scheme(self.c.dark);
        let over = self.hovered == id;
        let (bg, fg) = match kind {
            1 => (p.pop, if self.c.dark { 0x0e2827 } else { 0xffffff }),
            2 => (p.tint, p.pop),
            3 => (mix(p.alert, p.panel, 0.87), p.alert),
            _ => (p.button, p.fg),
        };
        rect(x, y, w, h, 8, if over { mix(bg, fg, 0.1) } else { bg });
        text(x + 3, y, w - 6, h, if w < 97 { 13 } else { 14 }, 5, fg, t);
        self.area(id, x, y, w, h);
    }
    fn toggle(&mut self, id: i32, x: i32, y: i32, w: i32, t: &str, on: bool) {
        let p = scheme(self.c.dark);
        text(
            x,
            y,
            w - 48,
            32,
            15,
            4,
            if self.hovered == id { p.pop } else { p.fg },
            t,
        );
        rect(
            x + w - 39,
            y + 6,
            39,
            21,
            11,
            if on { p.pop } else { p.hover },
        );
        rect(
            x + w - if on { 20 } else { 36 },
            y + 9,
            15,
            15,
            8,
            if on { p.panel } else { p.dim },
        );
        self.area(id, x, y, w, 32)
    }
    fn slider(&mut self, id: i32, x: i32, y: i32, w: i32, t: &str, f: f32, value: &str) {
        let p = scheme(self.c.dark);
        text(x, y, w - 75, 23, 14, 4, p.fg, t);
        text(x + w - 90, y, 90, 23, 14, 10, p.pop, value);
        rect(x, y + 33, w, 5, 3, p.hover);
        let dx = 7 + ((w - 14) as f32 * f.clamp(0., 1.)) as i32;
        rect(x, y + 33, dx, 5, 3, p.pop);
        rect(x + dx - 7, y + 28, 14, 14, 7, p.pop);
        rect(x + dx - 3, y + 32, 6, 6, 3, p.panel);
        self.area(id, x, y + 21, w, 29)
    }
    fn picker(&mut self, id: i32, x: i32, y: i32, w: i32, t: &str) {
        let p = scheme(self.c.dark);
        self.button(id, x, y, 32, 34, "‹", 0);
        self.button(id + 1, x + w - 32, y, 32, 34, "›", 0);
        text(x + 34, y, w - 68, 34, 14, 5, p.fg, t);
    }
    pub fn draw(&mut self) {
        let p = scheme(self.c.dark);
        let ru = self.c.ru;
        let tr = |a, b| if ru { a } else { b };
        let titles = if ru {
            [
                "Музыка",
                "Подсветка",
                "Клавиши",
                "Макросы",
                "Тест клавиш",
                "Сценарии",
                "Профили",
                "Настройки",
            ]
        } else {
            [
                "Music",
                "Lighting",
                "Keys",
                "Macros",
                "Key tester",
                "Automation",
                "Profiles",
                "Settings",
            ]
        };
        let icons = [
            '\u{e968}', '\u{e706}', '\u{e765}', '\u{e768}', '\u{e9d9}', '\u{e823}', '\u{e77b}',
            '\u{e713}',
        ];
        unsafe { host::start_frame(p.bg) }
        self.hits.clear();
        rect(0, 0, 191, 790, 0, p.side);
        rect(190, 0, 1, 790, 0, p.edge);
        for (i, h) in [12, 22, 32, 18, 10].into_iter().enumerate() {
            rect(
                25 + i as i32 * 6,
                48 - h / 2,
                4,
                h,
                2,
                if i == 2 { p.fg } else { p.pop },
            )
        }
        text(66, 26, 112, 41, 23, 4, p.fg, "Luma 82");
        text(25, 92, 155, 25, 12, 4, p.dim, tr("УСТРОЙСТВО", "DEVICE"));
        for (i, t) in titles.iter().enumerate() {
            let id = i as i32 + 1;
            let y = 126 + (i as i32) * 48 + if i >= 5 { 53 } else { 0 };
            let selected = self.page == i as i32;
            let col = if selected { p.pop } else { p.dim };
            if selected || self.hovered == id {
                rect(13, y, 164, 42, 10, if selected { p.tint } else { p.button })
            }
            if selected {
                rect(14, y + 11, 3, 20, 2, p.pop)
            }
            if i == 0 {
                for (j, h) in [6, 12, 18, 10, 6].into_iter().enumerate() {
                    rect(29 + j as i32 * 4, y + 21 - h / 2, 2, h, 1, col)
                }
            } else {
                icon(25, y + 8, 18, col, icons[i]);
            }
            text(
                61,
                y,
                114,
                42,
                15,
                4,
                if !selected && self.hovered == id {
                    p.fg
                } else {
                    col
                },
                t,
            );
            self.area(id, 13, y, 164, 42)
        }
        text(25, 385, 150, 25, 12, 4, p.dim, tr("СИСТЕМА", "SYSTEM"));
        let profile = self.c.p().clone();
        rect(20, 636, 151, 1, 0, p.edge);
        text(23, 651, 152, 28, 15, 4, p.fg, "AJAZZ AK820");
        text(23, 680, 148, 19, 12, 8, p.dim, "USB  /  WHITE");
        rect(24, 716, 8, 8, 4, if self.online { p.pop } else { p.alert });
        text(
            40,
            705,
            145,
            28,
            13,
            4,
            if self.online { p.pop } else { p.alert },
            if self.online {
                tr("Подключена", "Connected")
            } else {
                tr("Не подключена", "Disconnected")
            },
        );
        text(23, 748, 150, 19, 12, 8, p.dim, "LUMA   /   1.1.0");
        let page = self.page as usize;
        let offset = if self.tick == 0 {
            0
        } else {
            (6. * (1. - (self.tick.saturating_sub(self.tab_time) as f32 / 160.).min(1.)).powi(2))
                as i32
        };
        text(223, 16 + offset, 420, 46, 30, 4, p.fg, titles[page]);
        let sub = if ru {
            [
                "Сигнал подсветки и ритм системного звука",
                "19 встроенных эффектов и редактор кривой",
                "Назначения, сочетания и регулятор",
                "Запись и редактирование действий",
                "Проверка переключателей и частоты нажатий",
                "Расписание, простой и датчики",
                "Приложения и резервные копии",
                "Внешний вид, запуск и диагностика",
            ]
        } else {
            [
                "Backlight signal and system audio rhythm",
                "19 onboard effects and a curve editor",
                "Remaps, shortcuts and volume dial",
                "Record and edit actions",
                "Switch test and key frequencies",
                "Schedule, idle timer and sensors",
                "Application rules and backups",
                "Appearance, startup and diagnostics",
            ]
        };
        let subtitle = if page == 1 && matches!(self.src, Source::Audio | Source::Test) {
            tr(
                "Показан общий уровень. Рисунок создаёт клавиатура.",
                "Overall level only. The keyboard draws the pattern.",
            )
        } else {
            sub[page]
        };
        text(225, 62, 534, 22, 14, 0, p.dim, subtitle);
        self.button(
            9,
            748,
            31,
            210,
            39,
            &format!("{}   {}    ›", tr("Профиль", "Profile"), profile.title),
            0,
        );
        self.button(
            10,
            970,
            31,
            71,
            39,
            if ru { "RU / en" } else { "ru / EN" },
            0,
        );
        self.button(11, 1053, 31, 74, 39, "", 0);
        icon(
            1077,
            37,
            18,
            p.fg,
            if self.c.dark { '\u{e706}' } else { '\u{e708}' },
        );
        if matches!(page, 1 | 2 | 4) {
            self.keyboard(p)
        }
        match page {
            0 => self.audio_page(p),
            1 => self.light_page(p),
            2 => self.key_page(p),
            3 => self.macro_page(p),
            4 => self.stats_page(p),
            5 => self.rules_page(p),
            6 => self.profiles_page(p),
            _ => self.settings_page(p),
        }
        rect(222, 741, 905, 1, 0, p.edge);
        let status = if self.asleep {
            tr("Простой", "Idle")
        } else if self.dim {
            tr("Ночной режим", "Night mode")
        } else if self.tick < self.flash {
            tr("Уведомление", "Notification")
        } else {
            match self.src {
                Source::Board => {
                    if self.initiated {
                        tr("Встроенный эффект", "Onboard effect")
                    } else {
                        tr("Готово", "Ready")
                    }
                }
                Source::Audio => tr("Музыка", "Music"),
                Source::Cpu => "CPU",
                Source::Temp => "Core Temp",
                Source::Curve => tr("Своя кривая", "Custom curve"),
                Source::Test => tr("Проверка света", "Light test"),
            }
        };
        let msg = if self.busy != 0 {
            format!(
                "{}   {} / {}",
                tr("Передача", "Sending"),
                self.busy - 1,
                self.batch_size
            )
        } else if !self.message.is_empty() {
            self.message.clone()
        } else if self.frame.error != 0 && self.src == Source::Audio {
            format!(
                "WASAPI   {:08X}   ·   {}",
                self.frame.error,
                tr("Повторное подключение", "Reconnecting")
            )
        } else if !self.online {
            format!(
                "{}    /    HID  {}",
                tr("Только предпросмотр", "Preview only"),
                self.code
            )
        } else if unsafe { host::tray_ready() } == 0 {
            format!(
                "{}    ·    {}",
                status,
                tr(
                    "Трей недоступен. Закрытие окна завершит работу",
                    "Tray unavailable. Closing quits Luma"
                )
            )
        } else {
            format!(
                "{}    ·    {}",
                status,
                tr(
                    "Закрытие окна свернёт программу в трей",
                    "Closing the window keeps Luma in the tray"
                )
            )
        };
        text(
            224,
            749,
            660,
            30,
            13,
            0,
            if self.message.is_empty() {
                p.dim
            } else {
                p.pop
            },
            &msg,
        );
        let diag = if self.online {
            format!(
                "HID   {}   /   {:.2} {}",
                self.sent,
                self.last_us as f32 / 1000.,
                tr("мс", "ms")
            )
        } else {
            "USB   /   —".into()
        };
        text(893, 749, 234, 30, 13, 10, p.dim, &diag);
        if self.prompt != 0 {
            self.modal(p)
        }
        unsafe { host::present() }
    }
    fn keyboard(&mut self, p: Ink) {
        let q = self.c.p().clone();
        let dark = self.c.dark;
        let deck = if dark { 0x161b22 } else { 0xdde4eb };
        let bed = if dark { 0x272e39 } else { 0xc6d0dc };
        let cap = if dark { 0x303844 } else { 0xe7edf4 };
        let accent = if dark { 0x87e9d3 } else { 0x02796c };
        rect(223, 103, 904, 360, 18, p.edge);
        rect(224, 104, 902, 358, 17, deck);
        for i in 0..45 {
            for j in [0, 1] {
                rect(235 + i * 20, 112 + j * 341, 2, 2, 1, mix(deck, p.dim, 0.25))
            }
        }
        rect(244, 120, 863, 333, 17, mix(deck, 0x000000, 0.2));
        rect(244, 116, 863, 333, 17, mix(bed, p.dim, 0.25));
        rect(246, 118, 859, 329, 15, bed);
        let max = *self.counts.iter().max().unwrap_or(&1);
        let focus = self
            .keys
            .iter()
            .find(|k| k.code == self.last)
            .map(|k| (k.x, k.y))
            .unwrap_or((-60., -20.));
        let time = self.tick as f32 * 0.001;
        let age = self.tick.saturating_sub(self.press) as f32 / 1000.;
        for i in 0..self.keys.len() {
            let k = self.keys[i];
            let id = 1000 + k.code as i32;
            let x = 258 + (k.x * 51.).round() as i32;
            let y = 129 + (k.y * 48.).round() as i32;
            let w = (k.w * 51.).round() as i32 - 5;
            let h = 43;
            let down = self.down[k.code as usize];
            let sel = self.page == 2 && self.selected == k.code
                || self.page == 4 && self.selected == k.code;
            let d = (k.x - focus.0).hypot(k.y - focus.1);
            let level = if self.page == 4 {
                if down {
                    1.
                } else if self.c.stats && max > 0 {
                    (self.counts[k.code as usize] as f32 / max as f32).sqrt()
                } else if self.seen[k.code as usize] {
                    0.55
                } else {
                    0.
                }
            } else if self.page == 2 {
                if q.bindings.contains_key(&k.code) {
                    1.
                } else {
                    0.
                }
            } else if self.asleep {
                0.
            } else if matches!(self.src, Source::Audio | Source::Test) {
                // In the lighting editor show only aggregate level. The controller
                // owns the spatial pattern and sends no individual LED states.
                self.trace.current().map_or(0., |p| p.level as f32 / 255.)
            } else if self.src != Source::Board {
                self.amp / 255. * if self.dim { 0.25 } else { 1. }
            } else if self.page == 0 {
                0.18
            } else {
                fx(
                    q.mode,
                    k.x,
                    k.y,
                    time * (0.5 + q.speed as f32 * 0.55),
                    d,
                    age,
                    k.code,
                ) * if self.dim { 0.2 } else { q.bright as f32 / 5. }
            };
            let special = matches!(k.code, 41 | 40);
            let mut fill = if special {
                accent
            } else if k.code == 44 {
                mix(cap, accent, 0.27)
            } else if k.w > 1. || k.y == 0. || k.x > 14.9 {
                mix(cap, p.dim, 0.15)
            } else {
                cap
            };
            let mut ink = if special {
                if dark {
                    0x142624
                } else {
                    0xffffff
                }
            } else {
                p.fg
            };
            if self.page == 4 || self.page == 2 {
                fill = mix(cap, accent, level);
                ink = if level > 0.6 {
                    if dark {
                        0x142624
                    } else {
                        0xffffff
                    }
                } else {
                    p.fg
                }
            } else if !special {
                fill = mix(fill, 0xffffff, level * if dark { 0.44 } else { 1. });
                if level > 0.67 && dark {
                    ink = 0x101820
                }
            }
            if self.hovered == id || down {
                fill = mix(fill, p.dim, 0.28)
            }
            let edge = if sel || self.hovered == id {
                p.pop
            } else if down {
                0xffb663
            } else {
                mix(deck, 0xe9f9ff, level * 0.65)
            };
            rect(x - 1, y - 1, w + 2, h + 3, 7, edge);
            rect(
                x,
                y,
                w,
                h,
                6,
                mix(fill, 0x030916, if dark { 0.48 } else { 0.24 }),
            );
            rect(x + 1, y + if down { 3 } else { 1 }, w - 2, h - 5, 5, fill);
            if sel {
                rect(x + 7, y + 33, w - 14, 3, 1, ink)
            }
            if k.code == 44 {
                rect(x + w / 2 - 26, y + 24, 52, 2, 1, ink)
            } else {
                text(
                    x + 1,
                    y - 1,
                    w - 2,
                    h,
                    if k.name.len() > 3 {
                        12
                    } else if k.name.len() == 1 {
                        15
                    } else {
                        13
                    },
                    5,
                    ink,
                    k.name,
                )
            }
            if (self.page == 2 && q.bindings.contains_key(&k.code))
                || (self.page == 4 && self.seen[k.code as usize])
            {
                rect(x + w - 10, y + 5, 5, 5, 3, ink)
            }
            self.area(id, x - 1, y - 1, w + 3, h + 4)
        }
        let cx = 1066;
        let cy = 150;
        rect(cx - 26, cy - 26, 52, 52, 26, deck);
        rect(cx - 23, cy - 23, 46, 46, 23, p.dim);
        rect(cx - 21, cy - 21, 42, 42, 21, cap);
        for i in 0..24 {
            let a = i as f32 * TAU / 24.;
            let (s, c) = a.sin_cos();
            stroke(
                cx + (c * 18.) as i32,
                cy + (s * 18.) as i32,
                cx + (c * 20.) as i32,
                cy + (s * 20.) as i32,
                1.,
                p.dim,
            )
        }
        stroke(cx + 4, cy - 10, cx + 6, cy - 17, 2.4, p.pop);
        self.area(74, 1039, 123, 54, 54);
        for i in 0..3 {
            rect(
                1029,
                219 + i * 51,
                6,
                6,
                3,
                if i == 1 && q.game { p.pop } else { p.dim },
            );
        }
    }
}

impl App {
    fn light_page(&mut self, p: Ink) {
        let ru = self.c.ru;
        let tr = |a, b| if ru { a } else { b };
        let q = self.c.p().clone();
        card(223, 480, 577, 243, p);
        card(815, 480, 312, 243, p);
        text(
            244,
            492,
            400,
            34,
            17,
            4,
            p.fg,
            tr("Встроенные эффекты", "Onboard effects"),
        );
        for i in 0..19 {
            let on = q.mode == device::MODES[i] && self.src == Source::Board;
            self.button(
                100 + i as i32,
                241 + (i as i32 % 5) * 109,
                537 + i as i32 / 5 * 43,
                102,
                36,
                mode_name(i, ru),
                if on { 2 } else { 0 },
            )
        }
        self.button(76, 677, 666, 102, 36, tr("Своя кривая", "Custom"), 0);
        self.slider(
            5003,
            837,
            500,
            266,
            tr("Яркость", "Brightness"),
            (q.bright - 1) as f32 / 4.,
            &format!("{} / 5", q.bright),
        );
        if q.mode != 1 {
            self.slider(
                5004,
                837,
                566,
                266,
                tr("Скорость", "Speed"),
                (q.speed - 1) as f32 / 4.,
                &format!("{} / 5", q.speed),
            )
        } else {
            text(
                837,
                564,
                265,
                54,
                14,
                0,
                p.dim,
                tr(
                    "Статика без изменения скорости",
                    "Static light has no speed setting",
                ),
            )
        }
        self.button(
            15,
            837,
            636,
            267,
            39,
            tr("Применить подсветку", "Apply lighting"),
            1,
        );
        text(
            837,
            678,
            267,
            29,
            12,
            1,
            p.dim,
            tr("Клик по клавише для просмотра", "Click a key for a preview"),
        )
    }
    fn key_page(&mut self, p: Ink) {
        let ru = self.c.ru;
        let tr = |a, b| if ru { a } else { b };
        let q = self.c.p().clone();
        let n = name(&self.keys, self.selected);
        let assignment = match q.bindings.get(&self.selected) {
            Some(Bind::Key(x)) => name(&self.keys, *x).to_string(),
            Some(Bind::Combo(x, m)) => format!("{}{}", modifiers(*m), name(&self.keys, *x)),
            Some(Bind::Sequence(i)) => self.c.macros[*i].title.clone(),
            None => tr("По умолчанию", "Default").to_string(),
        };
        card(223, 480, 562, 243, p);
        card(800, 480, 327, 243, p);
        text(
            242,
            491,
            290,
            31,
            16,
            4,
            p.fg,
            &format!("{n}   →   {assignment}"),
        );
        self.button(47, 531, 491, 99, 31, tr("Сбросить", "Reset"), 0);
        self.button(48, 638, 491, 124, 31, tr("Очистить всё", "Clear all"), 0);
        self.picker(58, 242, 533, 154, name(&self.keys, self.target));
        self.button(
            50,
            405,
            533,
            109,
            34,
            if self.picking {
                tr("Нажми…", "Press…")
            } else {
                tr("Перехват", "Capture")
            },
            if self.picking { 2 } else { 0 },
        );
        for (i, t) in ["Ctrl", "Shift", "Alt", "Win"].iter().enumerate() {
            self.button(
                51 + i as i32,
                523 + i as i32 * 61,
                533,
                55,
                34,
                t,
                if self.mods & (1 << i) != 0 { 2 } else { 0 },
            )
        }
        for (i, t) in [
            "Ctrl+C",
            "Ctrl+V",
            "Ctrl+X",
            "Ctrl+Z",
            "Ctrl+S",
            "Ctrl+A",
            "Ctrl+Shift+Esc",
            "Win+D",
            "Win+R",
            "Win+I",
            "Alt+Tab",
            "Alt+F4",
        ]
        .iter()
        .enumerate()
        {
            let x = if i < 6 {
                242 + i as i32 * 88
            } else if i == 6 {
                242
            } else {
                352 + (i as i32 - 7) * 83
            };
            self.button(
                400 + i as i32,
                x,
                578 + i as i32 / 6 * 33,
                if i == 6 {
                    104
                } else if i < 6 {
                    82
                } else {
                    78
                },
                27,
                t,
                0,
            )
        }
        self.button(49, 242, 654, 150, 41, tr("Назначить", "Assign"), 1);
        if let Some(item) = self.c.macros.get(self.m) {
            let title = item.title.clone();
            self.picker(56, 404, 657, 220, &title);
            self.button(55, 633, 654, 129, 41, tr("+ Макрос", "+ Bind macro"), 2);
        } else {
            self.button(
                73,
                403,
                654,
                204,
                41,
                tr("Создать макрос", "Create a macro"),
                0,
            )
        }
        text(
            820,
            491,
            284,
            28,
            16,
            4,
            p.fg,
            tr("Регулятор громкости", "Volume dial"),
        );
        let what = if ru {
            [
                "Штатно",
                "Пуск / пауза",
                "Назад",
                "Вперёд",
                "Без звука",
                "Тише",
                "Громче",
                "Светомузыка",
                "Профиль",
            ]
        } else {
            [
                "Default",
                "Play / pause",
                "Previous",
                "Next",
                "Mute",
                "Volume −",
                "Volume +",
                "Music",
                "Profile",
            ]
        };
        for (i, n) in [
            (0, tr("Нажатие", "Press")),
            (1, tr("Влево", "Left")),
            (2, tr("Вправо", "Right")),
        ] {
            let y = 526 + 35 * i as i32;
            text(821, y, 109, 31, 14, 0, p.dim, n);
            self.button(44 + i as i32, 930, y, 176, 30, what[q.knob[i] as usize], 0)
        }
        text(
            821,
            631,
            287,
            20,
            12,
            0,
            p.dim,
            tr(
                "Для всех кнопок громкости Windows",
                "Applies to all Windows volume keys",
            ),
        );
        let (s, m) = q.counts();
        text(821, 659, 127, 34, 13, 8, p.fg, &format!("{s}/12 + {m}/12"));
        if self.online {
            self.button(39, 947, 657, 158, 38, tr("Записать", "Write keys"), 1)
        }
    }
    fn stats_page(&mut self, p: Ink) {
        let ru = self.c.ru;
        let tr = |a, b| if ru { a } else { b };
        card(223, 480, 530, 243, p);
        card(769, 480, 358, 243, p);
        text(
            244,
            493,
            306,
            30,
            17,
            4,
            p.fg,
            tr("Тест в этом окне", "Test in this window"),
        );
        self.button(23, 587, 493, 145, 32, tr("Начать заново", "Restart"), 0);
        let n = self.seen.iter().filter(|v| **v).count();
        let vals = [
            (tr("Проверено", "Tested"), format!("{n} / 81")),
            (
                tr("Клавиша", "Last key"),
                name(&self.keys, self.last).into(),
            ),
            (
                tr("Интервал", "Interval"),
                if self.interval == 0 {
                    "—".into()
                } else {
                    format!("{} {}", self.interval, tr("мс", "ms"))
                },
            ),
        ];
        for (i, (t, v)) in vals.iter().enumerate() {
            let x = 245 + i as i32 * 164;
            text(x, 538, 158, 25, 14, 0, p.dim, t);
            text(x, 566, 172, 46, 24, 4, p.fg, v)
        }
        rect(245, 622, 486, 6, 3, p.button);
        rect(245, 622, n as i32 * 6, 6, 3, p.pop);
        text(
            245,
            641,
            487,
            26,
            14,
            0,
            p.dim,
            tr(
                "Точки отмечают проверенные клавиши. Fn не передаётся.",
                "Dots mark tested keys. Fn is handled by the keyboard.",
            ),
        );
        text(
            245,
            670,
            487,
            26,
            14,
            0,
            p.dim,
            tr(
                "Автоповтор не учитывается. Интервал между нажатиями.",
                "Auto-repeat excluded. Times are measured between presses.",
            ),
        );
        self.toggle(
            21,
            790,
            493,
            315,
            tr("Локальная статистика", "Local counters"),
            self.c.stats,
        );
        text(
            790,
            545,
            314,
            46,
            32,
            4,
            p.fg,
            &format!("{}", self.counts.iter().sum::<u64>()),
        );
        text(
            790,
            590,
            314,
            24,
            14,
            0,
            p.dim,
            tr(
                "Нажатий на AK820, включая фон",
                "AK820 presses including background",
            ),
        );
        let top = self
            .keys
            .iter()
            .max_by_key(|k| self.counts[k.code as usize])
            .unwrap();
        let hot = if self.counts[top.code as usize] > 0 {
            name(&self.keys, top.code)
        } else {
            "—"
        };
        text(
            790,
            620,
            314,
            28,
            14,
            4,
            p.pop,
            &format!(
                "{}  {}    /    {}  × {}",
                tr("Лидер", "Top"),
                hot,
                name(&self.keys, self.selected),
                self.counts[self.selected as usize]
            ),
        );
        self.button(
            22,
            790,
            663,
            315,
            38,
            tr("Обнулить счётчики", "Reset counters"),
            0,
        );
    }
}
fn modifiers(m: u8) -> String {
    ["Ctrl+", "Shift+", "Alt+", "Win+"]
        .into_iter()
        .enumerate()
        .filter(|(i, _)| m & (1 << i) != 0)
        .map(|(_, x)| x)
        .collect()
}

impl App {
    fn macro_page(&mut self, p: Ink) {
        let ru = self.c.ru;
        let tr = |a, b| if ru { a } else { b };
        card(223, 103, 904, 82, p);
        self.button(60, 243, 125, 133, 38, tr("+ Создать", "+ New"), 1);
        let Some(m) = self.c.macros.get(self.m).cloned() else {
            text(
                399,
                123,
                685,
                40,
                15,
                0,
                p.dim,
                tr(
                    "Создай макрос, затем нажми «Запись» или добавь клавиши вручную.",
                    "Create a macro to record it or add keys manually.",
                ),
            );
            card(223, 203, 904, 520, p);
            icon(645, 322, 54, p.pop, '\u{e768}');
            text(
                263,
                411,
                824,
                50,
                24,
                5,
                p.fg,
                tr("Пока нет макросов", "No macros yet"),
            );
            text(
                275,
                462,
                800,
                33,
                16,
                1,
                p.dim,
                tr(
                    "До 30 действий и 255 повторов. Привязка доступна в разделе «Клавиши».",
                    "Up to 30 actions and 255 repeats. Assign a macro on the Keys page.",
                ),
            );
            return;
        };
        self.picker(
            56,
            395,
            127,
            339,
            &format!("{}/{}   {}", self.m + 1, self.c.macros.len(), m.title),
        );
        self.button(61, 756, 125, 157, 38, tr("Переименовать", "Rename"), 0);
        self.button(
            62,
            925,
            125,
            178,
            38,
            tr("Удалить макрос", "Delete macro"),
            3,
        );
        card(223, 201, 556, 522, p);
        card(795, 201, 332, 522, p);
        text(
            245,
            219,
            206,
            35,
            18,
            4,
            p.fg,
            &format!("{}   {}/30", tr("Действия", "Actions"), m.steps.len()),
        );
        self.button(
            64,
            456,
            217,
            161,
            39,
            &if self.fixed == 0 {
                tr("Свои интервалы", "Real timing").into()
            } else {
                format!("{} {} {}", tr("Пауза", "Fixed"), self.fixed, tr("мс", "ms"))
            },
            0,
        );
        self.button(
            63,
            629,
            217,
            129,
            39,
            if self.record {
                tr("Стоп", "Stop")
            } else {
                tr("Запись", "Record")
            },
            if self.record { 3 } else { 1 },
        );
        if self.record {
            text(
                245,
                261,
                513,
                31,
                14,
                4,
                p.alert,
                tr(
                    "Идёт запись. Нажми «Стоп» перед сменой окна.",
                    "Recording. Stop before switching windows.",
                ),
            )
        } else {
            text(
                245,
                261,
                513,
                31,
                13,
                0,
                p.dim,
                tr(
                    "Нажатие и отпускание считаются двумя действиями.",
                    "Press and release count as two separate actions.",
                ),
            )
        }
        for i in 0..30 {
            let x = 245 + i / 15 * 260;
            let y = 298 + i % 15 * 27;
            let selected = i as usize == self.step && self.step < m.steps.len();
            if selected || self.hovered == 300 + i {
                rect(x, y, 251, 25, 5, if selected { p.tint } else { p.button })
            }
            text(x + 6, y, 36, 25, 12, 8, p.dim, &format!("{:02}", i + 1));
            if let Some(a) = m.steps.get(i as usize) {
                text(
                    x + 40,
                    y,
                    128,
                    25,
                    14,
                    4,
                    if selected { p.pop } else { p.fg },
                    &format!(
                        "{}   {}",
                        if a.up { "↑" } else { "↓" },
                        name(&self.keys, a.code)
                    ),
                );
                text(
                    x + 150,
                    y,
                    94,
                    25,
                    13,
                    10,
                    p.dim,
                    &format!("{} {}", a.ms, tr("мс", "ms")),
                );
                self.area(300 + i, x, y, 252, 25)
            } else {
                rect(x + 41, y + 12, 200, 1, 0, p.edge)
            }
        }
        text(816, 218, 285, 30, 18, 4, p.fg, tr("Редактор", "Editor"));
        let target = name(&self.keys, self.target);
        self.picker(58, 816, 263, 165, target);
        self.button(
            50,
            992,
            263,
            113,
            34,
            if self.picking {
                tr("Нажми…", "Press…")
            } else {
                tr("Перехват", "Capture")
            },
            if self.picking { 2 } else { 0 },
        );
        self.button(
            71,
            816,
            308,
            289,
            36,
            tr("+ Добавить нажатие и отпускание", "+ Add press and release"),
            2,
        );
        if let Some(a) = m.steps.get(self.step) {
            self.button(72, 816, 355, 142, 36, tr("Заменить", "Replace key"), 0);
            self.button(
                68,
                965,
                355,
                140,
                36,
                if a.up {
                    tr("↑  Отпускание", "↑  Release")
                } else {
                    tr("↓  Нажатие", "↓  Press")
                },
                0,
            );
            self.slider(
                5010,
                816,
                407,
                197,
                tr("Пауза", "Delay"),
                (a.ms - 10) as f32 / 30990.,
                &format!("{} {}", a.ms, tr("мс", "ms")),
            );
            self.button(66, 1025, 412, 35, 34, "−", 0);
            self.button(67, 1069, 412, 35, 34, "+", 0);
            self.button(
                65,
                816,
                466,
                289,
                34,
                tr("Убрать действие", "Remove action"),
                3,
            )
        }
        self.slider(
            5009,
            816,
            530,
            197,
            tr("Повторы", "Repeats"),
            (m.repeat - 1) as f32 / 254.,
            &format!("× {}", m.repeat),
        );
        self.button(69, 1025, 534, 35, 34, "−", 0);
        self.button(70, 1069, 534, 35, 34, "+", 0);
        text(
            816,
            599,
            288,
            38,
            13,
            0,
            p.dim,
            tr(
                "Записывается только ввод на AK820.",
                "Only AK820 input is recorded.",
            ),
        );
        self.button(
            74,
            816,
            654,
            289,
            42,
            tr("К назначению клавиш", "Go to key assignment"),
            1,
        );
    }
    fn rules_page(&mut self, p: Ink) {
        let ru = self.c.ru;
        let tr = |a, b| if ru { a } else { b };
        let q = self.c.p().clone();
        card(223, 103, 440, 352, p);
        card(679, 103, 448, 352, p);
        text(
            247,
            119,
            380,
            36,
            19,
            4,
            p.fg,
            tr("Свой рисунок яркости", "Brightness curve"),
        );
        text(
            247,
            156,
            390,
            25,
            14,
            0,
            p.dim,
            tr(
                "Проведи по столбцам. Цикл из 12 шагов.",
                "Drag across the bars to draw a 12-step loop.",
            ),
        );
        for i in 0..12 {
            let x = 251 + i * 32;
            let h = (q.curve[i as usize] as i32 * 109 / 100).max(4);
            rect(x, 198, 23, 109, 6, p.button);
            rect(
                x,
                307 - h,
                23,
                h,
                5,
                if self.src == Source::Curve
                    && ((self.tick as f32 / 1000. * q.rate as f32 * 0.8) % 12.) as i32 == i
                {
                    p.fg
                } else {
                    p.pop
                },
            );
            self.area(5020 + i, x - 3, 198, 32, 109)
        }
        self.slider(
            5005,
            248,
            326,
            389,
            tr("Скорость", "Speed"),
            (q.rate - 1) as f32 / 9.,
            &format!("{} / 10", q.rate),
        );
        self.button(
            18,
            248,
            388,
            389,
            43,
            if self.src == Source::Curve {
                tr("Остановить", "Stop")
            } else {
                tr("Воспроизвести на AK820", "Play on AK820")
            },
            1,
        );
        text(704, 119, 391, 36, 19, 4, p.fg, tr("Режим сна", "Sleep"));
        let v = if self.c.idle == 0 {
            tr("Выкл", "Off").into()
        } else {
            format!("{} {}", self.c.idle, tr("мин", "min"))
        };
        self.slider(
            5006,
            704,
            167,
            398,
            tr("Гасить при простое", "Dim to zero after idle"),
            self.c.idle as f32 / 60.,
            &v,
        );
        self.toggle(
            25,
            704,
            235,
            398,
            tr("Ночной режим", "Night mode"),
            self.c.night,
        );
        self.slider(
            5007,
            704,
            276,
            398,
            tr("Начало", "Start"),
            self.c.from as f32 / 23.,
            &format!("{:02}:00", self.c.from),
        );
        self.slider(
            5008,
            704,
            339,
            398,
            tr("Конец", "End"),
            self.c.until as f32 / 23.,
            &format!("{:02}:00", self.c.until),
        );
        text(
            704,
            397,
            394,
            35,
            13,
            0,
            p.dim,
            tr(
                "Яркость 1 из 5 или 25% для динамических режимов",
                "Level 1 of 5 or 25% for dynamic effects",
            ),
        );
        card(223, 472, 440, 251, p);
        card(679, 472, 448, 251, p);
        text(247, 489, 391, 33, 18, 4, p.fg, tr("Процессор", "Processor"));
        for (i, (t, val, on)) in [
            (
                tr("Загрузка", "Usage"),
                format!("{}%", self.cpu.max(0)),
                Source::Cpu,
            ),
            (
                "Core Temp",
                if self.temp < 0 {
                    "—".into()
                } else {
                    format!("{} °C", self.temp)
                },
                Source::Temp,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 535 + i as i32 * 52;
            text(248, y, 136, 36, 15, 4, p.fg, t);
            text(380, y, 99, 36, 16, 8, p.pop, &val);
            if i == 0 || self.temp >= 0 {
                self.button(
                    19 + i as i32,
                    487,
                    y,
                    149,
                    35,
                    if self.src == on {
                        tr("Стоп", "Stop")
                    } else {
                        tr("Привязать", "Link")
                    },
                    if self.src == on { 2 } else { 0 },
                )
            }
        }
        text(
            247,
            650,
            397,
            43,
            13,
            0,
            p.dim,
            if self.temp < 0 {
                tr(
                    "Для температуры нужен запущенный Core Temp.",
                    "Run Core Temp to access temperature readings.",
                )
            } else {
                tr(
                    "Шкала температуры от 30 до 90 °C",
                    "Temperature range from 30 to 90 °C",
                )
            },
        );
        text(704, 489, 391, 33, 18, 4, p.fg, tr("События", "Events"));
        self.toggle(
            24,
            704,
            535,
            397,
            tr("Блокировать Win в Windows", "Block Windows keys"),
            q.game,
        );
        self.toggle(
            26,
            704,
            585,
            397,
            tr("Вспышка при смене профиля", "Flash when profile changes"),
            self.c.notify,
        );
        self.button(
            27,
            704,
            648,
            397,
            44,
            tr("Проверить уведомление", "Test notification"),
            0,
        );
    }
    fn profiles_page(&mut self, p: Ink) {
        let ru = self.c.ru;
        let tr = |a, b| if ru { a } else { b };
        let q = self.c.p().clone();
        card(223, 103, 435, 620, p);
        card(675, 103, 452, 342, p);
        card(675, 462, 452, 261, p);
        text(
            246,
            119,
            200,
            34,
            18,
            4,
            p.fg,
            tr("Мои профили", "My profiles"),
        );
        self.button(32, 484, 119, 149, 37, tr("+ Создать", "+ New"), 1);
        for i in 0..self.c.profiles.len() {
            let x = 244 + (i / 16) as i32 * 198;
            let y = 175 + (i % 16) as i32 * 33;
            let title = self.c.profiles[i].title.clone();
            let width = if self.c.profiles.len() > 16 { 190 } else { 390 };
            self.button(
                200 + i as i32,
                x,
                y,
                width,
                29,
                &title,
                if i == self.c.index { 2 } else { 0 },
            );
        }
        text(698, 119, 256, 38, 20, 4, p.fg, &q.title);
        self.button(30, 954, 122, 147, 34, tr("Имя профиля", "Rename"), 0);
        self.toggle(
            28,
            698,
            179,
            401,
            tr("Автопереключение", "Auto-switch"),
            self.c.auto,
        );
        text(
            698,
            224,
            401,
            27,
            14,
            0,
            p.dim,
            tr(
                "Имя процесса, например cs2.exe",
                "Executable name, e.g. cs2.exe",
            ),
        );
        self.button(
            31,
            698,
            256,
            401,
            38,
            if q.app.is_empty() {
                tr("Добавить приложение", "Assign application")
            } else {
                &q.app
            },
            0,
        );
        text(
            698,
            305,
            401,
            25,
            13,
            0,
            p.dim,
            tr(
                "Автоматически меняются свет, Win и регулятор.",
                "Lighting, Win lock and dial switch automatically.",
            ),
        );
        text(
            698,
            331,
            401,
            25,
            13,
            0,
            p.dim,
            tr(
                "Назначения записываются вручную.",
                "Write onboard bindings manually.",
            ),
        );
        self.button(33, 698, 380, 194, 41, tr("Дублировать", "Duplicate"), 2);
        if self.c.profiles.len() > 1 {
            self.button(34, 905, 380, 194, 41, tr("Удалить", "Delete"), 3)
        }
        text(
            698,
            479,
            401,
            33,
            18,
            4,
            p.fg,
            tr("Резервные копии", "Backups"),
        );
        text(
            698,
            523,
            401,
            26,
            14,
            0,
            p.dim,
            tr(
                "JSON включает профили и макросы без статистики.",
                "JSON includes profiles and macros without counters.",
            ),
        );
        text(
            698,
            553,
            401,
            28,
            14,
            0,
            p.dim,
            tr(
                "Папка LumaData рядом с программой.",
                "LumaData folder next to the executable.",
            ),
        );
        self.button(
            35,
            698,
            597,
            401,
            40,
            tr("Сохранить копию", "Back up now"),
            2,
        );
        self.button(36, 698, 654, 194, 42, tr("Экспорт JSON", "Export JSON"), 0);
        self.button(37, 905, 654, 194, 42, tr("Импорт JSON", "Import JSON"), 0);
    }
    fn settings_page(&mut self, p: Ink) {
        let ru = self.c.ru;
        let tr = |a, b| if ru { a } else { b };
        card(223, 103, 440, 306, p);
        card(679, 103, 448, 306, p);
        text(
            247,
            121,
            398,
            33,
            19,
            4,
            p.fg,
            tr("Программа", "Application"),
        );
        self.toggle(
            10,
            247,
            170,
            391,
            tr("Русский язык", "Use Russian"),
            self.c.ru,
        );
        self.toggle(
            11,
            247,
            217,
            391,
            tr("Тёмная тема", "Dark theme"),
            self.c.dark,
        );
        self.toggle(
            29,
            247,
            264,
            391,
            tr("Запускать с Windows в трее", "Start in tray with Windows"),
            self.boot,
        );
        if unsafe { host::tray_ready() } == 0 {
            text(
                247,
                323,
                391,
                26,
                14,
                0,
                p.dim,
                tr(
                    "Трей недоступен в этом сеансе Windows.",
                    "The tray is unavailable in this session.",
                ),
            );
            text(
                247,
                351,
                391,
                26,
                14,
                0,
                p.dim,
                tr(
                    "Закрытие окна завершит работу.",
                    "Closing the window will quit the app.",
                ),
            );
        } else {
            text(
                247,
                323,
                391,
                26,
                14,
                0,
                p.dim,
                tr(
                    "Левый клик в трее открывает окно.",
                    "Left-click the tray icon to restore the window.",
                ),
            );
            text(
                247,
                351,
                391,
                26,
                14,
                0,
                p.dim,
                tr(
                    "Правый клик открывает меню и выход.",
                    "Right-click it for controls and Quit.",
                ),
            );
        }
        text(704, 121, 385, 33, 19, 4, p.fg, tr("Устройство", "Device"));
        let rows = if self.online {
            [
                "SEMICO   /   USB Gaming Keyboard",
                "VID 1A2C       PID 9605",
                "REV 0116       HID 07  ·  01 16",
                "FF01:0001      FEATURE 8 B",
            ]
        } else {
            [
                tr("Ожидается", "Expected"),
                "VID 1A2C       PID 9605",
                "REV 0116       FF01:0001",
                "—",
            ]
        };
        for (i, t) in rows.iter().enumerate() {
            text(
                704,
                166 + i as i32 * 32,
                400,
                28,
                15,
                8,
                if i == 0 { p.pop } else { p.fg },
                t,
            )
        }
        self.button(12, 704, 329, 186, 45, tr("Найти AK820", "Rescan USB"), 0);
        if self.online {
            self.button(
                38,
                901,
                329,
                201,
                45,
                tr("Заводской сброс", "Factory reset"),
                3,
            )
        }
        card(223, 427, 904, 296, p);
        text(
            247,
            443,
            444,
            40,
            18,
            4,
            p.fg,
            tr("События этого запуска", "This session"),
        );
        if !self.log.is_empty() {
            self.button(75, 942, 447, 159, 33, tr("Очистить журнал", "Clear log"), 0)
        }
        for (i, s) in self.log.iter().enumerate() {
            text(247, 492 + 29 * i as i32, 846, 26, 14, 0, p.dim, s)
        }
        text(
            247,
            676,
            842,
            26,
            13,
            0,
            p.dim,
            tr(
                "Нет сетевых запросов. Звук и последовательность нажатий в статистику не попадают.",
                "Offline. Counters do not store audio or the sequence of keys.",
            ),
        );
    }
    fn modal(&mut self, p: Ink) {
        self.hits.clear();
        let ru = self.c.ru;
        let tr = |a, b| if ru { a } else { b };
        let (title, details) = match self.prompt {
            1 => (tr("Имя профиля", "Profile name"), ""),
            2 => (tr("Процесс Windows", "Executable name"), ""),
            3 => (tr("Имя макроса", "Macro name"), ""),
            4 => (
                tr("Заменить назначения на AK820?", "Replace onboard bindings?"),
                tr(
                    "Все старые назначения и макросы в памяти будут заменены.",
                    "All existing onboard bindings and macros will be replaced.",
                ),
            ),
            5 => (
                tr("Сбросить клавиатуру?", "Reset the keyboard?"),
                tr(
                    "Настройки и макросы в памяти AK820 будут удалены.",
                    "All onboard settings and macros will be erased.",
                ),
            ),
            6 => (
                tr("Обнулить статистику?", "Reset statistics?"),
                tr(
                    "Все локальные счётчики будут очищены.",
                    "Local counters will be cleared.",
                ),
            ),
            7 => (
                tr("Удалить профиль?", "Delete profile?"),
                tr(
                    "Настройки остальных профилей сохранятся.",
                    "Other profiles will be kept.",
                ),
            ),
            8 => (
                tr("Удалить макрос?", "Delete macro?"),
                tr(
                    "Связанные назначения удалятся из всех профилей.",
                    "Its bindings will be removed from every profile.",
                ),
            ),
            9 => (
                tr("Очистить назначения?", "Clear assignments?"),
                tr(
                    "Изменится только открытый профиль.",
                    "Only the open profile will change.",
                ),
            ),
            _ => (
                tr("Заменить локальные настройки?", "Replace local settings?"),
                tr(
                    "Перед импортом программа сохранит резервную копию.",
                    "A backup will be made before import.",
                ),
            ),
        };
        rect(347, 260, 660, 259, 21, p.side);
        rect(352, 265, 650, 249, 18, p.pop);
        rect(353, 266, 648, 247, 18, p.panel);
        text(380, 282, 585, 48, 22, 4, p.fg, title);
        if self.prompt <= 3 {
            rect(381, 349, 592, 46, 9, p.button);
            text(394, 349, 564, 46, 17, 0, p.pop, &format!("{}│", self.field));
        } else {
            text(381, 340, 594, 33, 16, 0, p.fg, details);
            if self.prompt == 4 || self.prompt == 5 {
                text(
                    381,
                    377,
                    584,
                    28,
                    14,
                    0,
                    p.alert,
                    tr(
                        "Предыдущие данные из памяти клавиатуры не считываются.",
                        "Previous onboard data cannot be read back.",
                    ),
                )
            }
        }
        self.button(9000, 606, 439, 166, 43, tr("Отмена", "Cancel"), 0);
        self.button(
            9001,
            786,
            439,
            187,
            43,
            if self.prompt <= 3 {
                tr("Сохранить", "Save")
            } else {
                tr("Подтвердить", "Confirm")
            },
            if self.prompt <= 3 { 1 } else { 3 },
        )
    }
}

impl App {
    fn audio_page(&mut self, p: Ink) {
        let ru = self.c.ru;
        let tr = |a, b| if ru { a } else { b };
        let m = self.c.p().music;
        let live = self.src == Source::Audio;
        let test = self.src == Source::Test;
        let demo = !live && !test;
        let offline;
        let trace = if demo {
            offline = crate::motion::demo(m);
            &offline
        } else {
            &self.trace
        };
        let cur = trace.current();
        let pct = cur.map_or(0, |v| (v.level as i32 * 100 + 127) / 255);
        let shape = cur.map_or(self.pattern(), |v| v.pattern);
        let accent2 = if self.c.dark { 0xb3bcff } else { 0x5b56b0 };
        let color = |k: u8| if k == 2 { accent2 } else { p.pop };
        card(223, 103, 520, 360, p);
        card(759, 103, 368, 360, p);
        card(223, 480, 520, 243, p);
        card(759, 480, 368, 243, p);
        text(
            245,
            118,
            251,
            31,
            18,
            4,
            p.fg,
            tr("Сигнал подсветки", "Backlight output"),
        );
        let badge = if demo {
            tr("Пример  ·  120 BPM", "Demo  ·  120 BPM")
        } else if !self.online {
            tr("Предпросмотр", "Preview")
        } else if self.asleep {
            tr("Режим сна", "Sleep")
        } else if test {
            tr("Тест  ·  120 BPM", "Test  ·  120 BPM")
        } else if self.frame.error != 0 {
            tr("Нет звука", "No audio")
        } else {
            tr("Выход USB", "USB output")
        };
        rect(558, 119, 164, 29, 14, p.tint);
        rect(
            571,
            130,
            7,
            7,
            4,
            if live && self.online && self.frame.error == 0 {
                p.pop
            } else {
                p.dim
            },
        );
        text(582, 119, 137, 29, 13, 5, p.pop, badge);
        let metric = if demo {
            format!("{}–{}%", m.floor, m.amount)
        } else if cur.is_some() {
            format!("{pct}%")
        } else {
            "—".into()
        };
        text(243, 151, 248, 53, 35, 4, p.fg, &metric);
        let status = if demo {
            tr("Диапазон сигнала", "Output range")
        } else {
            tr("Уровень команды", "Command level")
        };
        text(245, 201, 250, 20, 13, 0, p.dim, status);
        let desc = if demo && m.pattern == 3 {
            tr("Микс  01 + 02", "Mix  01 + 02").to_string()
        } else {
            format!("{}  0{shape}", tr("Рисунок", "Pattern"))
        };
        text(488, 161, 232, 33, 18, 6, color(shape), &desc);
        text(
            456,
            198,
            264,
            24,
            13,
            2,
            p.dim,
            if demo {
                tr("Симуляция без отправки", "Preview only, no USB output")
            } else {
                tr("Рисунок создаёт AK820", "Shape rendered by AK820")
            },
        );
        let (x0, x1, y0, y1) = (245, 717, 242, 391);
        for j in 0..=4 {
            let y = y0 + (y1 - y0) * j / 4;
            rect(x0, y, x1 - x0, 1, 0, p.edge);
        }
        let mut last: Option<(i32, i32, u64)> = None;
        let end = cur.map_or(0, |v| v.ms);
        let span = (crate::motion::POINTS as u64 - 1) * crate::motion::PERIOD;
        let mut last_x = 0;
        for v in trace.ordered() {
            let age = end.saturating_sub(v.ms);
            if age > span {
                continue;
            }
            let x = x1 - (age * (x1 - x0) as u64 / span) as i32;
            let y = y1 - (v.level as i32 * (y1 - y0) + 127) / 255;
            let ink = color(v.pattern);
            if let Some((px, py, ms)) = last {
                if v.ms - ms < 155 {
                    let width = (x - px).max(1);
                    rect(px, y, width, y1 - y, 0, mix(p.panel, ink, 0.12));
                    stroke(px, py, x, y, 2.1, ink);
                }
            }
            if v.beat {
                rect(x - 2, 401, 4, 4, 2, p.dim);
                rect(x - 3, y - 3, 6, 6, 3, ink);
            }
            last = Some((x, y, v.ms));
            last_x = x;
        }
        if let Some((_, y, _)) = last {
            rect(
                last_x - 6,
                y - 6,
                12,
                12,
                6,
                mix(p.panel, color(shape), 0.38),
            );
            rect(last_x - 3, y - 3, 6, 6, 3, color(shape));
        }
        text(244, 414, 128, 26, 12, 8, p.dim, tr("−6 с", "−6 s"));
        text(
            365,
            414,
            236,
            26,
            12,
            1,
            p.dim,
            tr("Точки отмечают удары", "Dots mark beats"),
        );
        text(
            600,
            414,
            119,
            26,
            12,
            10,
            p.dim,
            if demo {
                tr("ПРИМЕР", "DEMO")
            } else {
                tr("СЕЙЧАС", "NOW")
            },
        );
        text(
            781,
            117,
            322,
            35,
            18,
            4,
            p.fg,
            tr("Быстрые стили", "Quick styles"),
        );
        let labels = if ru {
            [
                ("Чёткий бит", "Яркий удар и глубокий спад"),
                ("Прибой", "Плавная волна с мягким фоном"),
                ("Двойной удар", "Эхо и смена рисунка по ритму"),
            ]
        } else {
            [
                ("Punch", "Strong hits with a deep decay"),
                ("Swell", "A slow wave over a soft base"),
                ("Double beat", "Echo with rhythmic pattern changes"),
            ]
        };
        for (i, (title, hint)) in labels.into_iter().enumerate() {
            let y = 161 + i as i32 * 78;
            let id = 80 + i as i32;
            let selected = m == crate::sound::Music::preset(i);
            let ink = if i == 1 { accent2 } else { p.pop };
            rect(
                781,
                y,
                323,
                68,
                11,
                if selected {
                    mix(p.panel, ink, 0.12)
                } else if self.hovered == id {
                    p.hover
                } else {
                    p.button
                },
            );
            if selected {
                rect(781, y + 12, 3, 44, 2, ink)
            }
            let bars = match i {
                0 => [4, 12, 28, 21, 12, 6, 3, 3, 4],
                1 => [5, 10, 17, 21, 24, 21, 17, 10, 5],
                _ => [4, 28, 17, 8, 4, 18, 13, 6, 4],
            };
            for (j, h) in bars.into_iter().enumerate() {
                rect(
                    798 + j as i32 * 4,
                    y + 34 - h / 2,
                    2,
                    h,
                    1,
                    if i == 2 && j >= 5 { accent2 } else { ink },
                )
            }
            text(
                849,
                y + 8,
                236,
                25,
                16,
                4,
                if selected { ink } else { p.fg },
                title,
            );
            text(849, y + 34, 250, 24, 13, 0, p.dim, hint);
            self.area(id, 781, y, 323, 68);
        }
        text(
            781,
            394,
            325,
            20,
            12,
            0,
            p.dim,
            tr(
                "Стиль меняет настройки текущего профиля.",
                "Styles update this profile’s settings.",
            ),
        );
        text(
            781,
            416,
            325,
            23,
            12,
            0,
            p.dim,
            tr(
                "Микс чередует 01 и 02 после серии ударов.",
                "Mix alternates 01 and 02 after a run of beats.",
            ),
        );
        text(
            245,
            491,
            253,
            34,
            18,
            4,
            p.fg,
            tr("Реакция на звук", "Audio response"),
        );
        self.button(
            14,
            504,
            492,
            98,
            34,
            if test {
                tr("Стоп", "Stop")
            } else {
                tr("Тест 8 с", "Test 8 s")
            },
            0,
        );
        self.button(
            13,
            610,
            492,
            113,
            34,
            if live {
                tr("Остановить", "Stop")
            } else {
                tr("Включить", "Start")
            },
            1,
        );
        let names = if ru {
            ["Бас", "Пульс", "Волна", "Спектр", "Эхо", "Прилив"]
        } else {
            ["Bass", "Pulse", "Wave", "Spectrum", "Echo", "Tide"]
        };
        for (i, t) in names.into_iter().enumerate() {
            self.button(
                [40, 41, 42, 43, 77, 78][i],
                244 + i as i32 * 81,
                540,
                74,
                34,
                t,
                if m.mode as usize == i { 2 } else { 0 },
            );
        }
        let f = self.frame;
        for i in 0..48 {
            let j = i / 3;
            let t = (i % 3) as f32 / 3.;
            let a = f.bands[j] * (1. - t) + f.bands[(j + 1).min(15)] * t;
            let h = (a * 57.) as i32 + 3;
            let x = 244 + i as i32 * 10;
            rect(x, 589, 6, 61, 3, p.button);
            rect(
                x,
                650 - h,
                6,
                h,
                3,
                if live || test {
                    mix(p.pop, accent2, i as f32 / 47.)
                } else {
                    p.dim
                },
            )
        }
        text(244, 655, 160, 20, 11, 8, p.dim, tr("35 Гц", "35 Hz"));
        text(394, 655, 170, 20, 11, 9, p.dim, tr("1 кГц", "1 kHz"));
        text(568, 655, 154, 20, 11, 10, p.dim, tr("16 кГц", "16 kHz"));
        let info = if test {
            tr(
                "Тестовый ритм  ·  по 4 секунды на каждый рисунок",
                "Test rhythm  ·  4 seconds per pattern",
            )
            .to_string()
        } else if f.rate != 0 {
            format!(
                "{}   ·   WASAPI   /   {} {}    ·    FFT 2048",
                tr("Входной спектр", "Input spectrum"),
                f.rate,
                tr("Гц", "Hz")
            )
        } else {
            tr(
                "Входной спектр  ·  Системный звук Windows",
                "Input spectrum  ·  Windows system output",
            )
            .into()
        };
        text(244, 680, 478, 29, 13, 0, p.dim, &info);
        text(781, 490, 131, 32, 17, 4, p.fg, tr("Рисунок", "Pattern"));
        for (i, title) in ["01", "02", tr("Микс", "Mix")].into_iter().enumerate() {
            let chosen = m.pattern == i as u8 + 1;
            self.button(
                [16, 17, 79][i],
                907 + i as i32 * 68,
                490,
                61,
                31,
                title,
                if chosen { 2 } else { 0 },
            );
            if i < 2 && (live || test) && shape == i as u8 + 1 {
                rect(924 + i as i32 * 68, 517, 26, 2, 1, color(shape))
            }
        }
        for (i, (id, t, x)) in [
            (5000, tr("Чувствительность", "Sensitivity"), m.gain),
            (5011, tr("Нижний уровень", "Minimum level"), m.floor),
            (5001, tr("Верхний уровень", "Maximum level"), m.amount),
            (5002, tr("Скорость реакции", "Response"), m.speed),
        ]
        .into_iter()
        .enumerate()
        {
            self.slider(
                id,
                781,
                524 + i as i32 * 47,
                323,
                t,
                x as f32 / 100.,
                &format!("{x}%"),
            )
        }
    }
}
