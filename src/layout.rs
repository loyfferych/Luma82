#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub code: u8,
    pub scan: u8,
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
}
pub fn keys() -> Vec<Key> {
    let mut keys = Vec::new();
    let mut put = |code, scan, name, x, y, w| {
        keys.push(Key {
            code,
            scan,
            name,
            x,
            y,
            w,
        })
    };
    put(41, 1, "Esc", 0., 0., 1.);
    for (i, n) in [
        "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
    ]
    .into_iter()
    .enumerate()
    {
        put(
            58 + i as u8,
            if i < 10 {
                59 + i as u8
            } else {
                87 + i as u8 - 10
            },
            n,
            1.25 + i as f32 + (i / 4) as f32 * 0.25,
            0.,
            1.,
        )
    }
    put(76, 211, "Del", 14., 0., 1.);
    put(53, 41, "~", 0., 1.25, 1.);
    for (i, n) in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="]
        .into_iter()
        .enumerate()
    {
        put(
            if i < 10 { 30 + i as u8 } else { 35 + i as u8 },
            2 + i as u8,
            n,
            1. + i as f32,
            1.25,
            1.,
        );
    }
    put(42, 14, "Backspace", 13., 1.25, 2.);
    for (i, (code, scan, n, w)) in [
        (43, 15, "Tab", 1.5),
        (57, 58, "Caps", 1.75),
        (225, 42, "Shift", 2.25),
    ]
    .into_iter()
    .enumerate()
    {
        put(code, scan, n, 0., 2.25 + i as f32, w)
    }
    for (r, (names, codes, sc, x)) in [
        (
            &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]"][..],
            &[20, 26, 8, 21, 23, 28, 24, 12, 18, 19, 47, 48][..],
            16,
            1.5,
        ),
        (
            &["A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'"][..],
            &[4, 22, 7, 9, 10, 11, 13, 14, 15, 51, 52][..],
            30,
            1.75,
        ),
        (
            &["Z", "X", "C", "V", "B", "N", "M", ",", ".", "/"][..],
            &[29, 27, 6, 25, 5, 17, 16, 54, 55, 56][..],
            44,
            2.25,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        for (i, &n) in names.iter().enumerate() {
            put(codes[i], sc + i as u8, n, x + i as f32, 2.25 + r as f32, 1.)
        }
    }
    put(49, 43, "\\", 13.5, 2.25, 1.5);
    put(40, 28, "Enter", 12.75, 3.25, 2.25);
    put(229, 54, "Shift", 12.25, 4.25, 1.75);
    for (i, (c, s, n)) in [
        (74, 199, "Home"),
        (75, 201, "PgUp"),
        (78, 209, "PgDn"),
        (77, 207, "End"),
    ]
    .into_iter()
    .enumerate()
    {
        put(c, s, n, 15.4, 1.25 + i as f32, 1.)
    }
    for (c, s, n, x, w) in [
        (224, 29, "Ctrl", 0., 1.25),
        (227, 219, "Win", 1.25, 1.25),
        (226, 56, "Alt", 2.5, 1.25),
        (44, 57, "", 3.75, 6.25),
        (230, 184, "Alt", 10., 1.),
        (223, 0, "Fn", 11., 1.),
        (228, 157, "Ctrl", 12., 1.),
    ] {
        put(c, s, n, x, 5.25, w)
    }
    put(82, 200, "↑", 14.2, 4.43, 1.);
    put(80, 203, "←", 13.2, 5.43, 1.);
    put(81, 208, "↓", 14.2, 5.43, 1.);
    put(79, 205, "→", 15.2, 5.43, 1.);
    keys
}
pub fn name(k: &[Key], c: u8) -> &'static str {
    match c {
        44 => "Space",
        224 => "L Ctrl",
        228 => "R Ctrl",
        225 => "L Shift",
        229 => "R Shift",
        226 => "L Alt",
        230 => "R Alt",
        70 => "PrtSc",
        71 => "ScrLk",
        72 => "Pause",
        73 => "Ins",
        101 => "Menu",
        168 => "Mute",
        169 => "Vol +",
        170 => "Vol −",
        _ => k.iter().find(|x| x.code == c).map_or("—", |x| x.name),
    }
}
pub fn target(c: u8) -> bool {
    matches!(c,4..=49|51..=82|101|168..=170|224..=230)
}
#[test]
fn correct_layout() {
    let k = keys();
    assert_eq!(k.len(), 82);
    for a in &k {
        assert_eq!(
            k.iter()
                .filter(|x| x.code == a.code || x.scan == a.scan)
                .count(),
            1
        );
        assert!(a.code == 223 || target(a.code));
    }
}
