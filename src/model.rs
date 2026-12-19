use crate::{layout, sound::Music};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub code: u8,
    pub up: bool,
    pub ms: u16,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Macro {
    pub title: String,
    pub repeat: u8,
    pub steps: Vec<Action>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bind {
    Key(u8),
    Combo(u8, u8),
    Sequence(usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub title: String,
    pub app: String,
    pub mode: u8,
    pub bright: u8,
    pub speed: u8,
    pub music: Music,
    pub curve: [u8; 12],
    pub rate: u8,
    pub knob: [u8; 3],
    pub game: bool,
    pub bindings: BTreeMap<u8, Bind>,
}
impl Profile {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.into(),
            app: String::new(),
            mode: 1,
            bright: 5,
            speed: 4,
            music: Music::default(),
            curve: [10, 25, 55, 90, 100, 75, 35, 20, 45, 65, 35, 15],
            rate: 4,
            knob: [0; 3],
            game: false,
            bindings: BTreeMap::new(),
        }
    }
    pub fn counts(&self) -> (usize, usize) {
        let n = self
            .bindings
            .values()
            .filter(|v| matches!(v, Bind::Key(_)))
            .count();
        (n, self.bindings.len() - n)
    }
    pub fn luma(&self, t: f32) -> u8 {
        let phase = (t * self.rate as f32 * 0.8).rem_euclid(12.);
        let i = phase as usize;
        let f = phase.fract();
        ((self.curve[i] as f32 * (1. - f) + self.curve[(i + 1) % 12] as f32 * f) * 2.55).round()
            as u8
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub profiles: Vec<Profile>,
    pub index: usize,
    pub macros: Vec<Macro>,
    pub ru: bool,
    pub dark: bool,
    pub stats: bool,
    pub auto: bool,
    pub idle: u8,
    pub night: bool,
    pub from: u8,
    pub until: u8,
    pub notify: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            profiles: vec![Profile::new("01"), Profile::new("02"), Profile::new("03")],
            index: 0,
            macros: vec![],
            ru: true,
            dark: true,
            stats: false,
            auto: false,
            idle: 0,
            night: false,
            from: 23,
            until: 7,
            notify: false,
        }
    }
}
impl Config {
    pub fn p(&self) -> &Profile {
        &self.profiles[self.index]
    }
    pub fn q(&mut self) -> &mut Profile {
        &mut self.profiles[self.index]
    }
    pub fn remove_macro(&mut self, i: usize) {
        self.macros.remove(i);
        for p in &mut self.profiles {
            p.bindings.retain(|_, b| {
                if let Bind::Sequence(j) = b {
                    if *j == i {
                        return false;
                    }
                    if *j > i {
                        *j -= 1
                    }
                }
                true
            })
        }
    }
    pub fn dim(&self, h: u8) -> bool {
        self.night
            && if self.from > self.until {
                h >= self.from || h < self.until
            } else {
                h >= self.from && h < self.until
            }
    }
}
// Bounded JSON reader for offline backups, including the original WebHID export.
#[derive(Debug)]
enum J {
    Str(String),
    Num(usize),
    Arr(Vec<J>),
    Obj(BTreeMap<String, J>),
    Nil,
}
type R<T> = Result<T, ()>;
struct Reader<'a>(&'a str);
impl Reader<'_> {
    fn take(&mut self, c: char) -> bool {
        self.0 = self.0.trim_start();
        if let Some(s) = self.0.strip_prefix(c) {
            self.0 = s;
            true
        } else {
            false
        }
    }
    fn string(&mut self) -> R<String> {
        if !self.take('"') {
            return Err(());
        }
        let mut out = String::new();
        loop {
            let c = self.0.chars().next().ok_or(())?;
            self.0 = &self.0[c.len_utf8()..];
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let t = self.0.chars().next().ok_or(())?;
                    self.0 = &self.0[t.len_utf8()..];
                    out.push(match t {
                        '\\' | '"' | '/' => t,
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        'u' => {
                            let u = u32::from_str_radix(self.0.get(..4).ok_or(())?, 16)
                                .map_err(|_| ())?;
                            self.0 = &self.0[4..];
                            char::from_u32(u).ok_or(())?
                        }
                        _ => return Err(()),
                    })
                }
                c if c.is_control() => return Err(()),
                _ => out.push(c),
            }
            if out.len() > 2048 {
                return Err(());
            }
        }
    }
    fn value(&mut self, d: u8) -> R<J> {
        if d > 12 {
            return Err(());
        }
        if self.take('{') {
            let mut o = BTreeMap::new();
            if self.take('}') {
                return Ok(J::Obj(o));
            }
            loop {
                let k = self.string()?;
                if !self.take(':') || o.insert(k, self.value(d + 1)?).is_some() {
                    return Err(());
                }
                if self.take('}') {
                    return Ok(J::Obj(o));
                }
                if !self.take(',') {
                    return Err(());
                }
            }
        } else if self.take('[') {
            let mut a = vec![];
            if self.take(']') {
                return Ok(J::Arr(a));
            }
            loop {
                a.push(self.value(d + 1)?);
                if self.take(']') {
                    return Ok(J::Arr(a));
                }
                if !self.take(',') {
                    return Err(());
                }
            }
        } else if self.0.starts_with('"') {
            Ok(J::Str(self.string()?))
        } else {
            let n = self.0.bytes().take_while(u8::is_ascii_digit).count();
            let num = self.0[..n].parse().map_err(|_| ())?;
            self.0 = &self.0[n..];
            Ok(J::Num(num))
        }
    }
}
impl J {
    fn at(&self, k: &str) -> &J {
        if let Self::Obj(o) = self {
            if let Some(v) = o.get(k) {
                return v;
            }
        }
        &J::Nil
    }
    fn arr(&self) -> R<&Vec<J>> {
        if let Self::Arr(a) = self {
            Ok(a)
        } else {
            Err(())
        }
    }
    fn text(&self) -> R<&str> {
        if let Self::Str(s) = self {
            if s.chars().count() <= 96 && !s.chars().any(|c| c.is_control()) {
                return Ok(s);
            }
        }
        Err(())
    }
    fn num(&self, a: usize, b: usize) -> R<usize> {
        if let Self::Num(i) = self {
            if (a..=b).contains(i) {
                return Ok(*i);
            }
        }
        Err(())
    }
    fn byte(&self, a: usize, b: usize) -> R<u8> {
        Ok(self.num(a, b)? as u8)
    }
    fn code(&self) -> R<u8> {
        let c = self.byte(1, 230)?;
        if layout::target(c) {
            Ok(c)
        } else {
            Err(())
        }
    }
    fn vec<const N: usize>(&self, max: usize) -> R<[u8; N]> {
        let v = self.arr()?;
        if v.len() != N {
            return Err(());
        }
        let mut x = [0; N];
        for (i, b) in v.iter().enumerate() {
            x[i] = b.byte(0, max)?
        }
        Ok(x)
    }
}
fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}
impl Config {
    pub fn encode(&self) -> String {
        let macros = self
            .macros
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let steps = m
                    .steps
                    .iter()
                    .map(|s| {
                        format!(
                            r#"{{"code":{},"action":{},"delay":{}}}"#,
                            s.code,
                            1 + s.up as u8,
                            s.ms
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    r#"{{"name":{},"id":"m{}","repeatCount":{},"actions":[{}]}}"#,
                    quote(&m.title),
                    i,
                    m.repeat,
                    steps
                )
            })
            .collect::<Vec<_>>()
            .join(",\n");
        let profiles=self.profiles.iter().map(|p|{
   let binds=p.bindings.iter().map(|(k,b)|match b{
    Bind::Key(c)=>format!(r#""{k}":{{"type":"single","targetCode":{c}}}"#),
    Bind::Combo(c,m)=>format!(r#""{k}":{{"type":"shortcut","targetCode":{c},"mods":{m}}}"#),
    Bind::Sequence(i)=>format!(r#""{k}":{{"type":"macro","macroId":"m{i}"}}"#)
   }).collect::<Vec<_>>().join(",");
   let m=p.music;
   format!(r#"{{"name":{},"app":{},"lighting":{{"mode":{},"brightness":{},"speed":{}}},"music":{:?},"floor":{},"curve":{:?},"rate":{},"knob":{:?},"game":{},"bindings":{{{}}}}}"#,
    quote(&p.title),quote(&p.app),p.mode,p.bright,p.speed,[m.mode,m.gain,m.amount,m.speed,m.pattern],m.floor,p.curve,p.rate,p.knob,p.game as u8,binds)
  }).collect::<Vec<_>>().join(",\n");
        format!("{{\"luma\":1,\"activeProfileIndex\":{},\"options\":{:?},\n\"profiles\":[{}],\n\"macros\":[{}]}}",self.index,[self.ru as u8,self.dark as u8,self.stats as u8,self.auto as u8,self.idle,self.night as u8,self.from,self.until,self.notify as u8],profiles,macros)
    }
    pub fn decode(s: &str) -> R<Self> {
        if s.len() > 1_048_576 {
            return Err(());
        }
        let mut r = Reader(s.trim_start_matches('\u{feff}'));
        let j = r.value(0)?;
        if !r.0.trim().is_empty() {
            return Err(());
        }
        let mut c = Self::default();
        c.profiles.clear();
        let native = !matches!(j.at("luma"), J::Nil);
        if native {
            j.at("luma").num(1, 1)?;
            let [ru, dark, stats, auto, idle, night, from, until, notify] =
                j.at("options").vec(120)?;
            if idle > 60
                || from > 23
                || until > 23
                || [ru, dark, stats, auto, night, notify]
                    .iter()
                    .any(|i| *i > 1)
            {
                return Err(());
            }
            c.ru = ru != 0;
            c.dark = dark != 0;
            c.stats = stats != 0;
            c.auto = auto != 0;
            c.idle = idle;
            c.night = night != 0;
            c.from = from;
            c.until = until;
            c.notify = notify != 0;
        }
        let mut ids = vec![];
        for x in j.at("macros").arr()? {
            let id = x.at("id").text()?;
            if ids.len() >= 64 || ids.contains(&id) {
                return Err(());
            }
            ids.push(id);
            let mut m = Macro {
                title: x.at("name").text()?.into(),
                repeat: x.at("repeatCount").byte(1, 255)?,
                steps: vec![],
            };
            for a in x.at("actions").arr()? {
                if m.steps.len() >= 30 {
                    return Err(());
                }
                m.steps.push(Action {
                    code: a.at("code").code()?,
                    up: a.at("action").byte(1, 2)? == 2,
                    ms: a.at("delay").num(10, 31000)? as u16,
                });
            }
            c.macros.push(m)
        }
        let keys = layout::keys();
        for x in j.at("profiles").arr()? {
            if c.profiles.len() >= 32 {
                return Err(());
            }
            let mut p = Profile::new(x.at("name").text()?);
            let l = x.at("lighting");
            p.mode = l.at("mode").byte(1, 20)?;
            if p.mode == 2 {
                return Err(());
            }
            p.bright = l.at("brightness").byte(1, 5)?;
            p.speed = l.at("speed").byte(1, 5)?;
            if native {
                p.app = x.at("app").text()?.to_string();
                let [mode, gain, amount, speed, pattern] = x.at("music").vec(100)?;
                if mode > 5 || !(1..=3).contains(&pattern) {
                    return Err(());
                }
                let floor = match x.at("floor") {
                    J::Nil => if pattern == 2 { 52 } else { 24 }.min(amount),
                    v => v.byte(0, amount as usize)?,
                };
                p.music = Music {
                    floor,
                    mode,
                    gain,
                    amount,
                    speed,
                    pattern,
                };
                p.curve = x.at("curve").vec(100)?;
                p.rate = x.at("rate").byte(1, 10)?;
                p.knob = x.at("knob").vec(8)?;
                p.game = x.at("game").byte(0, 1)? != 0;
            }
            let J::Obj(binds) = x.at("bindings") else {
                return Err(());
            };
            for (k, v) in binds {
                let k = k.parse::<u8>().map_err(|_| ())?;
                if k == 223 || !keys.iter().any(|q| q.code == k) {
                    return Err(());
                }
                let b = match v.at("type").text()? {
                    "single" => Bind::Key(v.at("targetCode").code()?),
                    "shortcut" => {
                        Bind::Combo(v.at("targetCode").code()?, v.at("mods").byte(0, 15)?)
                    }
                    "macro" => {
                        let id = v.at("macroId").text()?;
                        Bind::Sequence(ids.iter().position(|v| *v == id).ok_or(())?)
                    }
                    _ => return Err(()),
                };
                p.bindings.insert(k, b);
            }
            let (n, m) = p.counts();
            if n > 12 || m > 12 {
                return Err(());
            }
            c.profiles.push(p);
        }
        if c.profiles.is_empty() {
            return Err(());
        }
        c.index = j.at("activeProfileIndex").num(0, c.profiles.len() - 1)?;
        Ok(c)
    }
}
pub fn dir() -> PathBuf {
    std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join("LumaData")
}
pub fn save(path: &Path, data: &str) -> bool {
    let mut temp = path.as_os_str().to_os_string();
    temp.push(".new");
    let tmp = PathBuf::from(temp);
    if let Some(p) = path.parent() {
        if fs::create_dir_all(p).is_err() {
            return false;
        }
    }
    fs::write(&tmp, data).is_ok() && fs::rename(tmp, path).is_ok()
}
pub fn read(path: &Path) -> R<Config> {
    if fs::metadata(path).map_err(|_| ())?.len() > 1048576 {
        return Err(());
    }
    Config::decode(&fs::read_to_string(path).map_err(|_| ())?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let mut c = Config::default();
        c.q().title = "Игры \"тест\" 2".into();
        c.q().knob = [1, 3, 5];
        c.q().bindings.insert(20, Bind::Combo(6, 1));
        c.q().bindings.insert(30, Bind::Sequence(0));
        c.macros.push(Macro {
            title: "Работа".into(),
            repeat: 55,
            steps: vec![Action {
                code: 5,
                up: true,
                ms: 1200,
            }],
        });
        assert_eq!(c, Config::decode(&c.encode()).unwrap());
        c.remove_macro(0);
        assert_eq!(c.p().bindings.len(), 1);
    }
    #[test]
    fn bad_input() {
        for s in [
            "{}",
            "[{",
            "",
            r#"{"profiles":[]}"#,
            &Config::default()
                .encode()
                .replace("\"mode\":1", "\"mode\":2"),
            &"[".repeat(2000),
        ] {
            assert!(Config::decode(s).is_err())
        }
    }
    #[test]
    fn web() {
        let s = r#"{"profiles":[{"name":"Default","id":"p","bindings":{"4":{"type":"single","targetCode":5,"label":"B"}},"lighting":{"mode":5,"brightness":3,"speed":1}}],"activeProfileIndex":0,"macros":[]}"#;
        assert_eq!(Config::decode(s).unwrap().p().bindings[&4], Bind::Key(5));
    }
    #[test]
    fn midnight() {
        let mut c = Config::default();
        c.night = true;
        assert!(c.dim(23) && c.dim(0) && !c.dim(7) && !c.dim(19))
    }
}

#[test]
fn upgrade_v1_music() {
    let mut c = Config::default();
    c.q().music = Music {
        mode: 0,
        gain: 80,
        amount: 80,
        speed: 80,
        pattern: 1,
        floor: 24,
    };
    let json = c.encode().replace(",\"floor\":24", "");
    let mut recovered = Config::decode(&json).unwrap();
    assert_eq!(recovered, c);
    recovered.q().music = Music::preset(2);
    assert_eq!(Config::decode(&recovered.encode()).unwrap(), recovered);
    assert!(Config::decode(&c.encode().replace("\"floor\":24", "\"floor\":81")).is_err());
}
