use crate::model::{Action, Bind, Config};
use std::{
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::{Duration, Instant},
};
pub type Packet = [u8; 64];
extern "C" {
    fn connect_device(feature: *mut u8) -> i32;
    fn close_device();
    fn put_report(p: *const u8) -> i32;
}
pub const MODES: [u8; 19] = [
    1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
];
fn cmd(x: &[u8]) -> Packet {
    let mut p = [0; 64];
    p[..x.len()].copy_from_slice(x);
    p
}
pub fn light(mode: u8, level: u8, speed: u8) -> Packet {
    assert!(MODES.contains(&mode) && (1..=5).contains(&level) && (1..=5).contains(&speed));
    cmd(&[7, 255, 255, mode - 1, level - 1, speed - 1])
}
pub fn music(pattern: u8, amount: u8) -> Packet {
    assert!((1..=2).contains(&pattern));
    cmd(&[7, 0x23, 0x45, 0x67, 0x89, pattern, amount])
}
pub fn factory() -> Packet {
    cmd(&[7, 0xf0, 0xaa])
}
fn delay(a: &Action) -> u8 {
    let t = a.ms.clamp(10, 31000);
    // The vendor encoder shares bit 5 across the 50 and 100 ms ranges.
    let code = match t {
        10..=310 => t / 10,
        311..=1550 => 32 + t / 50,
        1551..=3100 => 32 + t / 100,
        _ => 96 + t / 1000,
    };
    (code as u8) | if a.up { 128 } else { 0 }
}
fn chunks(raw: &[u8], prefix: u8) -> Vec<Packet> {
    raw.chunks_exact(48)
        .map(|p| {
            let mut out = [0; 64];
            for (b, c) in out.chunks_exact_mut(8).zip(p.chunks_exact(6)) {
                b[0] = 7;
                b[1] = prefix;
                b[2..].copy_from_slice(c)
            }
            out
        })
        .collect()
}
pub fn sync(c: &Config) -> Option<Vec<Packet>> {
    // Six payload bytes per eight-byte record. Exactly 16 USB transfers for 12 rows.
    let mut raw = [0; 768];
    let mut map = [0; 48];
    let (mut i, mut j) = (0, 0);
    for (&k, b) in &c.p().bindings {
        if k == 223 {
            return None;
        }
        let (steps, count) = match *b {
            Bind::Key(x) => {
                if j >= 12 {
                    return None;
                }
                map[j] = k;
                map[12 + j] = x;
                j += 1;
                continue;
            }
            Bind::Combo(x, mask) => {
                let mut keys: Vec<u8> = (0..4)
                    .filter(|n| mask & (1 << n) != 0)
                    .map(|n| 224 + n)
                    .collect();
                keys.push(x);
                let s = keys
                    .iter()
                    .map(|&code| Action {
                        code,
                        up: false,
                        ms: 10,
                    })
                    .chain(keys.iter().rev().map(|&code| Action {
                        code,
                        up: true,
                        ms: 10,
                    }))
                    .collect();
                (s, 1)
            }
            Bind::Sequence(idx) => {
                let item = c.macros.get(idx)?;
                (item.steps.clone(), item.repeat)
            }
        };
        if steps.is_empty() || steps.len() > 30 || i >= 12 || count == 0 {
            return None;
        }
        let row = &mut raw[i * 64..i * 64 + 64];
        row[2] = k;
        row[3] = count;
        let mut held = [false; 256];
        for (idx, a) in steps.iter().enumerate() {
            if held[a.code as usize] != a.up {
                return None;
            }
            held[a.code as usize] = !a.up;
            row[4 + 2 * idx] = a.code;
            row[5 + 2 * idx] = delay(a);
        }
        if held.iter().any(|b| *b) {
            return None;
        }
        i += 1
    }
    let mut sequence = vec![cmd(&[7, 1, 0x23, 0x45, 0x67])];
    sequence.extend(chunks(&raw, 0x88));
    sequence.push(cmd(&[7, 0xab, 0xcd, 0xef]));
    sequence.push(cmd(&[7, 0x76, 0x54, 0x32, 0x10]));
    sequence.extend(chunks(&map, 0x99));
    sequence.push(cmd(&[7, 0xfe, 0xdc, 0xba]));
    Some(sequence)
}
pub enum Job {
    Find,
    Write(Packet),
    Batch(Vec<Packet>),
    End(Option<Packet>),
}
pub enum Reply {
    Found(i32, [u8; 8]),
    Sent(i32, u64),
    Progress(usize),
    Done(i32),
}
pub struct Device {
    pub tx: SyncSender<Job>,
    pub rx: Receiver<Reply>,
    handle: Option<thread::JoinHandle<()>>,
}
impl Device {
    pub fn start() -> Self {
        let (tx, recv) = mpsc::sync_channel(2);
        let (send, rx) = mpsc::channel();
        let handle = thread::spawn(move || {
            let mut ready = false;
            let write = |p: &Packet| unsafe { put_report(p.as_ptr()) };
            while let Ok(job) = recv.recv() {
                let result = match job {
                    Job::Find => {
                        let mut bytes = [0; 8];
                        let mut code = unsafe { connect_device(bytes.as_mut_ptr()) };
                        if code == 0 && bytes[..3] != [7, 1, 0x16] {
                            code = -3;
                            unsafe { close_device() }
                        }
                        ready = code == 0;
                        Reply::Found(code, bytes)
                    }
                    Job::Write(p) => {
                        let now = Instant::now();
                        let e = if ready { write(&p) } else { -1 };
                        ready = e == 0;
                        Reply::Sent(e, now.elapsed().as_micros() as u64)
                    }
                    Job::Batch(packets) => {
                        let mut e = -1;
                        if ready {
                            for (i, p) in packets.iter().enumerate() {
                                thread::sleep(Duration::from_millis(match i {
                                    1 => 50,
                                    17 => 60,
                                    18 => 100,
                                    _ => 35,
                                }));
                                e = write(p);
                                if e != 0 {
                                    ready = false;
                                    break;
                                }
                                let _ = send.send(Reply::Progress(i + 1));
                            }
                        }
                        Reply::Done(e)
                    }
                    Job::End(p) => {
                        if let Some(b) = p {
                            if ready {
                                write(&b);
                            }
                        }
                        break;
                    }
                };
                if send.send(result).is_err() {
                    break;
                }
            }
            unsafe { close_device() }
        });
        Self {
            tx,
            rx,
            handle: Some(handle),
        }
    }
    pub fn finish(&mut self, restore: Option<Packet>) {
        let _ = self.tx.send(Job::End(restore));
        if let Some(t) = self.handle.take() {
            let _ = t.join();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packets() {
        assert_eq!(&music(2, 173)[..8], &[7, 35, 69, 103, 137, 2, 173, 0]);
        assert_eq!(&light(5, 5, 4)[..8], &[7, 255, 255, 4, 4, 3, 0, 0]);
        for m in MODES {
            assert!(light(m, 1, 1)[6..].iter().all(|i| *i == 0))
        }
    }
    #[test]
    fn sync_21() {
        let mut c = Config::default();
        c.q().bindings.insert(4, Bind::Key(5));
        c.q().bindings.insert(25, Bind::Combo(6, 1));
        let p = sync(&c).unwrap();
        assert_eq!(p.len(), 21);
        assert_eq!(&p[1][..8], &[7, 136, 0, 0, 25, 1, 224, 1]);
        assert_eq!(&p[1][8..16], &[7, 136, 6, 1, 6, 129, 224, 129]);
        assert_eq!(p[19][2], 4);
        assert_eq!(p[19][18], 5);
        for x in &p[1..17] {
            for y in x.chunks_exact(8) {
                assert_eq!(y[..2], [7, 136]);
            }
        }
    }
    #[test]
    fn limits() {
        let mut c = Config::default();
        for k in 4..17 {
            c.q().bindings.insert(k, Bind::Key(81));
        }
        assert!(sync(&c).is_none());
    }
    #[test]
    fn delay_bounds() {
        for (ms, x) in [(10, 1), (310, 31), (1550, 63), (31000, 127)] {
            assert_eq!(
                delay(&Action {
                    code: 4,
                    up: true,
                    ms
                }),
                128 + x
            );
        }
    }
}

// Manual integration test. The normal offline suite must never write to USB.
#[test]
#[ignore = "Physical 9605/0116 only. Changes the light and ends on static white at 5/5."]
fn hardware_light_cycle() {
    let mut d = Device::start();
    d.tx.send(Job::Find).unwrap();
    assert!(matches!(
        d.rx.recv_timeout(Duration::from_secs(3)),
        Ok(Reply::Found(0, _))
    ));
    for (mode, bright, speed) in [(3, 4, 3), (5, 5, 4), (10, 5, 4), (1, 5, 4)] {
        d.tx.send(Job::Write(light(mode, bright, speed))).unwrap();
        let Reply::Sent(e, us) = d.rx.recv_timeout(Duration::from_secs(3)).unwrap() else {
            panic!("Unexpected reply")
        };
        println!("Mode {mode} level {bright} speed {speed}: result {e}, {us} us");
        assert_eq!(e, 0);
        if mode != 1 {
            thread::sleep(Duration::from_secs(5));
        }
    }
    d.finish(None);
}
