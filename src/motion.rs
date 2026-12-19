//! Translate a stream of FFT frames into the single level accepted by the AK820.
//! All time constants are in seconds. No key positions are inferred from the FFT.
use crate::sound::{Frame, Music};
use std::f32::consts::TAU;

pub const PERIOD: u64 = 36;
pub const POINTS: usize = 168;

#[derive(Clone, Copy, Default)]
pub struct Point {
    pub ms: u64,
    pub level: u8,
    pub pattern: u8,
    pub beat: bool,
    pub valid: bool,
}
pub struct Trace {
    pub samples: [Point; POINTS],
    head: usize,
    last_beat: u64,
}
impl Default for Trace {
    fn default() -> Self {
        Self {
            samples: [Point::default(); POINTS],
            head: 0,
            last_beat: 0,
        }
    }
}
impl Trace {
    pub fn push(&mut self, ms: u64, level: u8, pattern: u8, attacks: u64) {
        if let Some(last) = self.current() {
            if ms.saturating_sub(last.ms) < PERIOD {
                return;
            }
        }
        let beat = attacks > self.last_beat;
        self.last_beat = attacks;
        self.samples[self.head] = Point {
            ms,
            level,
            pattern,
            beat,
            valid: true,
        };
        self.head = (self.head + 1) % POINTS;
    }
    pub fn current(&self) -> Option<Point> {
        let p = self.samples[(self.head + POINTS - 1) % POINTS];
        p.valid.then_some(p)
    }
    pub fn ordered(&self) -> impl Iterator<Item = &Point> {
        self.samples[self.head..]
            .iter()
            .chain(&self.samples[..self.head])
            .filter(|p| p.valid)
    }
}

fn follow(prev: f32, target: f32, dt: f32, tau: f32) -> f32 {
    prev + (target - prev) * (-(-dt / tau).exp_m1())
}

pub struct Motion {
    age: f32,
    since: f32,
    last_hits: u64,
    last_blocks: u64,
    interval: f32,
    phrase: u32,
    alternate: bool,
    switch_age: f32,
    input: bool,
    body: f32,
    bed: f32,
    treble: f32,
    phase: f32,
    level: f32,
    accent: f32,
}
impl Default for Motion {
    fn default() -> Self {
        Self {
            age: 10.,
            since: 10.,
            last_hits: 0,
            last_blocks: 0,
            interval: 0.5,
            phrase: 0,
            alternate: false,
            switch_age: 0.,
            input: false,
            body: 0.,
            bed: 0.,
            treble: 0.,
            phase: 0.,
            level: 0.,
            accent: 0.,
        }
    }
}
impl Motion {
    pub fn pattern(&self, m: Music) -> u8 {
        match m.pattern {
            3 => 1 + self.alternate as u8,
            2 => 2,
            _ => 1,
        }
    }
    pub fn step(&mut self, m: Music, f: &Frame, elapsed: f32) -> f32 {
        let dt = elapsed.clamp(0.001, 0.10);
        if f.blocks < self.last_blocks {
            self.last_hits = 0;
            self.age = 10.;
            self.phrase = 0
        }
        self.last_blocks = f.blocks;
        self.age += dt;
        self.since += dt;
        self.switch_age += dt;
        // A short quiet gap is common inside a beat. Keep the floor, then fade out.
        self.input = f.error == 0 && f.rms > if self.input { 0.000085 } else { 0.00018 };
        if self.input {
            self.since = 0.;
        }
        let active = self.since < 0.32;
        let hit = f.attacks > self.last_hits && self.since < 0.14;
        self.last_hits = f.attacks;
        if hit {
            if (0.28..=1.0).contains(&self.age) {
                self.interval += 0.24 * (self.age - self.interval);
            }
            self.age = 0.;
            self.accent = (0.5 + f.bass * 0.4 + f.level * 0.23).min(1.);
            self.phrase = self.phrase.wrapping_add(1);
            // Change the onboard shape on phrase boundaries only. Avoid a random
            // walk through the patterns on every volume fluctuation.
            if m.pattern == 3 && self.phrase >= 8 && self.switch_age >= 3.8 {
                self.alternate = !self.alternate;
                self.switch_age = 0.;
                self.phrase = 0;
            }
        }
        if self.since > 1.0 {
            self.phrase = 0;
            self.alternate = false;
            self.switch_age = 0.;
        }
        if m.pattern != 3 {
            self.phrase = 0;
            self.alternate = false;
            self.switch_age = 0.;
        }
        let response = m.speed as f32 * 0.01;
        let gain = 0.46 + m.gain as f32 * 0.0105;
        let speed = 1. - response;
        let release = (0.095 + 0.21 * speed).min(self.interval * 0.48);
        let hit_env = self.accent * (-(self.age - 0.058).max(0.) / release).exp();
        let bass = f.bass * f.bass;
        let body = f.level * f.level;
        self.body = follow(
            self.body,
            bass,
            dt,
            if bass > self.body { 0.045 } else { 0.13 },
        );
        self.bed = follow(self.bed, body, dt, 0.23);
        self.treble = follow(self.treble, f.high * f.high, dt, 0.085);
        // Integrate the phase instead of driving it from the wall clock. Tempo
        // changes follow recent hits gradually, without discontinuous jumps.
        self.phase = (self.phase + dt / (self.interval * 2.)).fract();
        let wave = 0.5 - 0.5 * (self.phase * TAU).cos();
        let halo = 0.5 - 0.5 * (self.phase * TAU + 1.4).cos();
        let profile = match m.mode {
            0 => 0.62 * self.body + 0.065 * self.bed + hit_env * 0.92,
            1 => 0.1 * self.bed + 1.12 * hit_env,
            2 => wave * (0.14 + 0.9 * self.bed.sqrt()) + 0.24 * hit_env + 0.10 * self.treble,
            3 => {
                let mut weight = 0.;
                for (i, &v) in f.bands.iter().enumerate() {
                    weight += v * v * (0.65 + 0.055 * i as f32);
                }
                weight / 16. * 0.88 + self.treble * 0.46 + hit_env * 0.56
            }
            4 => {
                let echo_at = (self.interval * 0.52).clamp(0.17, 0.32);
                let echo = (-((self.age - echo_at) / 0.067).powi(2)).exp();
                self.accent * (1.17 * (-(self.age - 0.038).max(0.) / 0.076).exp() + 0.63 * echo)
                    + 0.05 * self.bed
            }
            _ => {
                (0.12 + 0.55 * halo + 0.27 * wave) * self.bed.sqrt()
                    + 0.37 * hit_env
                    + 0.28 * self.treble
            }
        };
        // A soft knee preserves contrast on compressed tracks. Held notes
        // sustain the bed; a new transient has room to produce a real peak.
        let x = profile * gain;
        let trim = if x < 0.8 {
            x
        } else {
            0.8 + 0.2 * (1. - (-(x - 0.8) * 5.).exp())
        };
        let lo = m.floor.min(m.amount) as f32 * 0.01;
        let hi = m.amount as f32 * 0.01;
        let target = if active {
            lo + (hi - lo) * trim.clamp(0., 1.)
        } else {
            0.
        };
        let attack = 0.017 + speed * 0.064;
        let decay = if !active {
            0.16
        } else if m.mode == 4 {
            0.05 + speed * 0.055
        } else {
            0.069 + speed * 0.108
        };
        let next = follow(
            self.level,
            target,
            dt,
            if target > self.level { attack } else { decay },
        );
        let limit = dt
            * if target > self.level {
                6.5 + response * 7.0
            } else {
                3.4 + response * 3.1
            };
        self.level = (self.level + (next - self.level).clamp(-limit, limit)).clamp(0., hi);
        if self.level < 0.001 && !active {
            self.level = 0.;
        }
        self.level * 255.
    }
}

/// A fixed 120 BPM input, shared by the labelled graph and the 8-second
/// keyboard test. It is never mixed into the user's audio session.
pub fn beat(now: u64) -> Frame {
    let t = (now % 500) as f32 / 500.;
    let hit = (-t * 6.0).exp();
    let mut f = Frame {
        attacks: now / 500 + 1,
        blocks: now / 10 + 1,
        level: 0.36 + hit * 0.52,
        bass: 0.19 + 0.78 * hit,
        high: 0.24 + 0.47 * (-((t - 0.48) / 0.12).powi(2)).exp(),
        ..Frame::default()
    };
    f.rms = f.level * 0.12;
    f.bands = std::array::from_fn(|b| {
        if b < 5 {
            f.bass
        } else if b < 12 {
            f.level
        } else {
            f.high
        }
    });
    f
}
pub fn demo(m: Music) -> Trace {
    let mut trace = Trace::default();
    let mut motion = Motion::default();
    for i in 0..POINTS as u64 {
        let now = i * PERIOD;
        let f = beat(now);
        let level = motion.step(m, &f, PERIOD as f32 * 0.001);
        trace.push(now, level.round() as u8, motion.pattern(m), f.attacks);
    }
    trace
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::Analyzer;
    const DT: f32 = 0.036;
    fn playing() -> Frame {
        Frame {
            rms: 0.11,
            level: 0.72,
            bass: 0.58,
            high: 0.27,
            bands: [0.5; 16],
            ..Default::default()
        }
    }
    #[test]
    fn bounded_and_silent() {
        for mode in 0..6 {
            let m = Music {
                mode,
                amount: 84,
                floor: 32,
                ..Music::default()
            };
            let mut env = Motion::default();
            let mut f = playing();
            for i in 0..100 {
                if i % 13 == 0 {
                    f.attacks += 1;
                }
                let v = env.step(m, &f, DT);
                assert!(v.is_finite() && v <= 214.21);
                if i > 5 {
                    assert!(v >= 81.4);
                }
            }
            let mut silent = Frame::default();
            silent.attacks = f.attacks;
            for _ in 0..6 {
                assert!(env.step(m, &silent, DT) >= 81.4);
            }
            let mut prev = 255.;
            for _ in 0..48 {
                let v = env.step(m, &silent, DT);
                assert!(v <= prev + 0.001);
                prev = v;
            }
            assert_eq!(prev, 0.);
        }
    }
    #[test]
    fn six_distinct_envelopes() {
        let mut scenes: Vec<Vec<u8>> = Vec::new();
        for mode in 0..6 {
            let v: Vec<_> = demo(Music {
                mode,
                ..Music::default()
            })
            .ordered()
            .map(|s| s.level)
            .collect();
            assert!(v.iter().max().unwrap() - v.iter().min().unwrap() > 30);
            for other in &scenes {
                assert!(
                    v.iter()
                        .zip(other)
                        .filter(|(x, y)| x.abs_diff(**y) > 5)
                        .count()
                        > 35
                );
            }
            scenes.push(v);
        }
    }
    #[test]
    fn mix_never_sends_a_third_pattern() {
        let mut motion = Motion::default();
        let m = Music::preset(2);
        let mut f = playing();
        let mut last = 1;
        let mut flips = 0;
        let mut earlier = 0;
        for i in 0..600 {
            if i % 14 == 0 {
                f.attacks += 1
            }
            motion.step(m, &f, DT);
            let now = motion.pattern(m);
            assert!(now == 1 || now == 2);
            if now != last {
                assert_eq!(i % 14, 0);
                assert!((i - earlier) as f32 * DT >= 3.8);
                earlier = i;
                flips += 1;
                last = now;
            }
        }
        assert!((4..=5).contains(&flips));
    }
    #[test]
    fn echo_has_a_second_crest() {
        let mut state = Motion::default();
        let mut f = playing();
        let m = Music::preset(2);
        for _ in 0..20 {
            state.step(m, &f, DT);
        }
        f.attacks = 1;
        let v: Vec<_> = (0..14).map(|_| state.step(m, &f, DT)).collect();
        let peak = v[6..10].iter().copied().fold(0., f32::max);
        assert!(
            v[2] > peak && peak > v[5] + 12. && peak > v[13] + 30.,
            "{v:?}"
        );
    }
    #[test]
    fn steady_tone_does_not_flicker() {
        let m = Music {
            gain: 80,
            amount: 80,
            speed: 80,
            ..Music::default()
        };
        let mut a = Analyzer::new();
        let mut e = Motion::default();
        let mut hi = 0f32;
        let mut lo = 255f32;
        for i in 0..120 {
            let samples: [f32; 1728] =
                std::array::from_fn(|j| (TAU * 88. * (1728 * i + j) as f32 / 48000.).sin() * 0.16);
            a.feed(&samples, 48000);
            let v = e.step(m, &a.frame, DT);
            if i > 50 {
                hi = hi.max(v);
                lo = lo.min(v);
            }
        }
        assert_eq!(a.frame.attacks, 1);
        assert!(hi - lo < 3.);
    }
    #[test]
    fn compressed_beat_keeps_contrast() {
        let m = Music {
            gain: 80,
            amount: 80,
            speed: 80,
            ..Music::default()
        };
        let mut a = Analyzer::new();
        let mut e = Motion::default();
        let mut values = Vec::new();
        for i in 0..500 {
            let samples: [f32; 1728] = std::array::from_fn(|j| {
                let t = (1728 * i + j) as f32 / 48000.;
                let hit = (-(t % 0.5) * 12.).exp();
                (0.056 + 0.13 * hit) * (TAU * t * 88.).sin()
                    + 0.02 * (TAU * t * 337.).sin()
                    + 0.03 * (TAU * t * 5200.).sin() * (-(t % 0.25) * 35.).exp()
                    + 0.03 * (TAU * t * 134.).sin()
            });
            a.feed(&samples, 48000);
            let v = e.step(m, &a.frame, DT);
            if i >= 56 {
                values.push(v)
            }
        }
        values.sort_by(f32::total_cmp);
        let range = values[values.len() * 9 / 10] - values[values.len() / 10];
        assert_eq!(a.frame.attacks, 36);
        assert!(range > 55., "range {range}");
    }
    #[test]
    fn trace_order() {
        let mut history = Trace::default();
        for i in 0..1000 {
            history.push(PERIOD * i, i as u8, 1, i / 14)
        }
        assert_eq!(history.ordered().count(), POINTS);
        assert_eq!(
            history.ordered().next().unwrap().ms,
            (1000 - POINTS as u64) * PERIOD
        );
        assert_eq!(history.current().unwrap().ms, 999 * PERIOD);
    }
}
