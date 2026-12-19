use std::{
    f32::consts::TAU,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
const N: usize = 2048;
#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    pub bass: f32,
    pub high: f32,
    pub level: f32,
    pub rms: f32,
    pub bands: [f32; 16],
    pub rate: u32,
    pub error: i32,
    pub blocks: u64,
    pub attacks: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Music {
    pub mode: u8,
    pub gain: u8,
    pub amount: u8,
    pub speed: u8,
    pub pattern: u8,
    pub floor: u8,
}
impl Default for Music {
    fn default() -> Self {
        Self {
            mode: 0,
            gain: 55,
            amount: 100,
            floor: 24,
            speed: 70,
            pattern: 1,
        }
    }
}
impl Music {
    pub fn preset(i: usize) -> Self {
        match i {
            0 => Self {
                mode: 1,
                gain: 62,
                amount: 100,
                floor: 16,
                speed: 82,
                pattern: 1,
            },
            1 => Self {
                mode: 2,
                gain: 64,
                amount: 100,
                floor: 49,
                speed: 44,
                pattern: 2,
            },
            _ => Self {
                mode: 4,
                gain: 69,
                amount: 100,
                floor: 26,
                speed: 76,
                pattern: 3,
            },
        }
    }
}
pub struct Analyzer {
    buf: [f32; N],
    win: [f32; N],
    rot: [(f32, f32); N / 2],
    pos: usize,
    hop: usize,
    peak: f32,
    trend: f32,
    prev: f32,
    gate: f32,
    pub frame: Frame,
}
impl Analyzer {
    pub fn new() -> Self {
        Self {
            buf: [0.; N],
            win: std::array::from_fn(|i| 0.5 - 0.5 * (TAU * i as f32 / N as f32).cos()),
            rot: std::array::from_fn(|i| {
                let a = -TAU * i as f32 / N as f32;
                (a.cos(), a.sin())
            }),
            pos: 0,
            hop: 0,
            peak: 0.01,
            trend: 0.,
            prev: 0.,
            gate: 0.,
            frame: Frame::default(),
        }
    }
    pub fn feed(&mut self, values: &[f32], rate: u32) {
        let hop = (rate as usize / 100).clamp(64, 1024);
        for x in values {
            self.buf[self.pos] = x.clamp(-1., 1.);
            self.pos = (self.pos + 1) & (N - 1);
            self.hop += 1;
            if self.hop >= hop {
                self.hop = 0;
                self.fft(rate, hop as f32 / rate as f32);
            }
        }
    }
    fn fft(&mut self, rate: u32, dt: f32) {
        let mut v = [(0f32, 0f32); N];
        let mut rms = 0.;
        for i in 0..N {
            let x = self.buf[(i + self.pos) & (N - 1)];
            v[i.reverse_bits() >> (usize::BITS - N.trailing_zeros())].0 = x * self.win[i];
            if i >= N - 512 {
                rms += x * x;
            }
        }
        let mut step = 2;
        while step <= N {
            let half = step / 2;
            for i in (0..N).step_by(step) {
                for j in 0..half {
                    let (a, b) = v[i + j];
                    let (c, d) = v[i + j + half];
                    let (co, si) = self.rot[j * N / step];
                    let r = c * co - d * si;
                    let im = c * si + d * co;
                    v[i + j] = (a + r, b + im);
                    v[i + j + half] = (a - r, b - im);
                }
            }
            step *= 2;
        }
        let mut bands = [0f32; 16];
        let (mut bass, mut high) = (0f32, 0f32);
        let boundaries = [
            50., 80., 115., 160., 220., 320., 460., 640., 930., 1400., 2100., 3100., 4500., 6600.,
            9600., 16000.,
        ];
        let mut band = 0;
        for (i, &(re, im)) in v[..N / 2].iter().enumerate().skip(1) {
            let hz = i as f32 * rate as f32 / N as f32;
            if hz < 22. {
                continue;
            }
            while band < 16 && hz > boundaries[band] {
                band += 1
            }
            if band >= 16 {
                break;
            }
            let p = (re * re + im * im) * (4.0 / (N * N) as f32);
            bands[band] += p;
            if hz <= 165. {
                bass += p
            }
            if hz >= 3100. {
                high += p
            }
        }
        let rms = (rms / 512.).sqrt();
        let bass = bass.sqrt();
        let high = high.sqrt();
        self.peak = (self.peak * (-dt / 1.8).exp())
            .max(rms)
            .max(bass)
            .max(0.004);
        let norm = |x: f32| ((x - 0.00007).max(0.) / self.peak).min(1.).sqrt();
        let hit = bass * 0.8 + rms * 0.2;
        self.gate -= dt;
        let f = &mut self.frame;
        f.rms = rms;
        if self.gate <= 0.
            && hit > self.trend * 1.37 + 0.00032
            && hit > self.prev * 1.12 + 0.0001
            && hit > self.peak * 0.095
        {
            self.gate = 0.21;
            f.attacks += 1;
        }
        self.trend += (hit - self.trend) * (1. - (-dt / 0.29).exp());
        self.prev += (hit - self.prev) * (1. - (-dt / 0.042).exp());
        f.rate = rate;
        f.blocks += 1;
        f.level = norm(rms);
        f.bass = norm(bass);
        f.high = norm(high * 1.8);
        for (a, b) in f.bands.iter_mut().zip(bands) {
            *a = norm(b.sqrt() * 1.7).max(*a * 0.83)
        }
    }
}
extern "C" {
    fn capture_audio(c: *mut std::ffi::c_void) -> i32;
}
struct Shared {
    stop: AtomicBool,
    frame: Mutex<Frame>,
}
struct Context {
    a: Analyzer,
    state: Arc<Shared>,
    last: Instant,
}
#[no_mangle]
unsafe extern "C" fn samples(p: *const f32, n: u32, rate: u32, c: *mut Context) -> i32 {
    let c = &mut *c;
    if c.state.stop.load(Ordering::Relaxed) {
        return 0;
    }
    c.a.frame.rate = rate;
    if n != 0 {
        c.a.feed(std::slice::from_raw_parts(p, n as usize), rate);
        c.last = Instant::now();
    } else if c.last.elapsed() > Duration::from_millis(95) {
        c.a.feed(&[0.; N], rate);
    }
    *c.state.frame.lock().unwrap() = c.a.frame;
    1
}
pub struct Sound {
    state: Arc<Shared>,
    thread: Option<thread::JoinHandle<()>>,
}
impl Sound {
    pub fn start() -> Self {
        let state = Arc::new(Shared {
            stop: AtomicBool::new(false),
            frame: Mutex::new(Frame::default()),
        });
        let s = state.clone();
        let thread = thread::spawn(move || {
            while !s.stop.load(Ordering::Relaxed) {
                let mut c = Context {
                    a: Analyzer::new(),
                    state: s.clone(),
                    last: Instant::now(),
                };
                let result = unsafe { capture_audio((&mut c as *mut Context).cast()) };
                if result == 0 {
                    break;
                }
                *s.frame.lock().unwrap() = Frame {
                    error: result,
                    ..Frame::default()
                };
                for _ in 0..20 {
                    if s.stop.load(Ordering::Relaxed) {
                        return;
                    }
                    thread::sleep(Duration::from_millis(50))
                }
            }
        });
        Self {
            state,
            thread: Some(thread),
        }
    }
    pub fn get(&self) -> Frame {
        *self.state.frame.lock().unwrap()
    }
}
impl Drop for Sound {
    fn drop(&mut self) {
        self.state.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn tone(hz: f32, rate: u32) -> Vec<f32> {
        (0..rate / 4)
            .map(|i| (TAU * hz * i as f32 / rate as f32).sin() * 0.16)
            .collect()
    }
    #[test]
    fn low_and_high() {
        for r in [44100, 48000, 96000] {
            let mut d = Analyzer::new();
            d.feed(&tone(90., r), r);
            assert!(d.frame.bass > 0.7 && d.frame.high < 0.03);
            d.feed(&tone(7000., r), r);
            assert!(d.frame.bass < 0.03 && d.frame.high > 0.7)
        }
    }
    #[test]
    fn beats() {
        let mut d = Analyzer::new();
        for _ in 0..5 {
            d.feed(&tone(70., 48000), 48000);
            d.feed(&[0.; 12000], 48000)
        }
        assert_eq!(d.frame.attacks, 5);
        assert!(d.frame.bass < 0.01)
    }
    #[test]
    fn silence() {
        let mut d = Analyzer::new();
        d.feed(&[0.; 5000], 48000);
        assert_eq!(d.frame.attacks, 0);
        assert_eq!(d.frame.bands, [0.; 16]);
    }
}
