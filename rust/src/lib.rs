// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M425 Trim Module (DSP audit 2026-12-13, issue XTM.WBSps.ca#129; was TRM-1): line up a feed, flip a microphone's
//! polarity, mute a group of channels, in the Audio Tap.
//!
//! Every channel (1 … 64) has its own GAIN (−60 … +24 dB), MUTE and Ø (polarity); ALL is a master on top of them
//! (its gain adds, its MUTE mutes every channel, its Ø flips every channel). Each channel's gain is one signed number,
//! ±10^(dB/20) or 0, and every change of it (a turn, MUTE, Ø) runs as a straight line over 10 ms, as the M457
//! PreMix's gains do (`PreMix.WBSps.ca/rust/src/worker.rs` RAMP_S): never a click, and Ø turns through zero. At
//! the end of a ramp the gain is the exact target, so a channel with Ø and 0 dB gives −x, sample for sample.
//!
//! Settings (JSON, as every insert of Ward-Beck-Plugin-Core/inserts):
//! - `insert` IN / OUT (OUT: straight through)
//! - `sel` the channel the GAIN / MUTE / Ø keys work on: 0 = ALL, 1 … 64
//! - `gain_db`, `mute`, `invert` of the selected channel (or of ALL)
//! - `ch_gain_db`, `ch_mute`, `ch_invert`: the 64 channels' own (lists), so a save and a load keep every channel
//!
//! Meters: `lamp` (IN), `muted` / `inverted` (lamps: the selected channel or ALL is muted / flipped), `now_db` (the
//! selected channel's whole gain now, ALL included).

use serde_json::{json, Map, Value};

/// The most channels a flow has. Why: the Tap's racks take 1 … 64 channels (wbs-rackio MAX_CHANNELS).
pub const MAX_CH: usize = 64;
/// The lowest GAIN, dB. Why: the audit's item 2.6 ("GAIN −60 … +24 dB").
pub const GAIN_MIN_DB: f32 = -60.0;
/// The highest GAIN, dB.
pub const GAIN_MAX_DB: f32 = 24.0;
/// The time of every gain change, s. Why: the M457 PreMix's 10 ms ramp; the issue's "gain changes ramp without a step".
pub const RAMP_S: f32 = 0.01;

/// One channel's (or ALL's) controls. Why: ALL and the 64 channels have the same three.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Strip {
    gain_db: f32,
    mute: bool,
    invert: bool,
}

impl Strip {
    /// Unity, on, not flipped. Why: a new module changes nothing until it is set.
    const UNITY: Strip = Strip { gain_db: 0.0, mute: false, invert: false };
}

/// The M425: ALL, the 64 channels, the selection and the gains on their ramps.
pub struct Trim {
    insert: bool,
    all: Strip,
    ch: [Strip; MAX_CH],
    sel: usize,
    /// Per channel: the gain now, the gain it goes to, the step per sample and the samples left on the ramp.
    now: Vec<f32>,
    to: Vec<f32>,
    inc: Vec<f32>,
    left: Vec<u32>,
    rate: u32,
}

impl Default for Trim {
    fn default() -> Self {
        Trim::new()
    }
}

/// Reads a number in `lo … hi`. Why: every insert refuses a value out of its range (the Tap's API says why).
fn num(k: &str, v: &Value, lo: f32, hi: f32) -> Result<f32, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))? as f32;
    if !(lo..=hi).contains(&x) {
        return Err(format!("{k} {x} is outside {lo} … {hi}"));
    }
    Ok(x)
}

/// Reads a flag. Why: the keys are true / false.
fn flag(k: &str, v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| format!("{k} must be true or false"))
}

/// Reads a list of up to 64 values with `each`. Why: the channels' own settings come back as lists from a save.
fn list<T>(k: &str, v: &Value, each: impl Fn(&Value) -> Result<T, String>) -> Result<Vec<T>, String> {
    let a = v.as_array().ok_or_else(|| format!("{k} must be a list"))?;
    if a.len() > MAX_CH {
        return Err(format!("{k} has {} values, at most {MAX_CH}", a.len()));
    }
    a.iter().map(each).collect()
}

impl Trim {
    /// A trim at unity on every channel, IN. Why: Plugin-Core's ModuleDef makes each new rack module with it.
    pub fn new() -> Trim {
        Trim { insert: true, all: Strip::UNITY, ch: [Strip::UNITY; MAX_CH], sel: 0, now: Vec::new(), to: Vec::new(), inc: Vec::new(), left: Vec::new(), rate: 0 }
    }

    /// The strip the keys work on (ALL or one channel). Why: GAIN / MUTE / Ø follow the selection.
    fn picked(&mut self) -> &mut Strip {
        if self.sel == 0 { &mut self.all } else { &mut self.ch[self.sel - 1] }
    }
    fn picked_ref(&self) -> &Strip {
        if self.sel == 0 { &self.all } else { &self.ch[self.sel - 1] }
    }

    /// Gives channel `c`'s signed gain as set: 0 when muted, else ±10^((ALL + channel dB)/20).
    ///
    /// Why: one signed number per channel lets MUTE and Ø ramp the same way as GAIN.
    pub fn target(&self, c: usize) -> f32 {
        let s = self.ch[c.min(MAX_CH - 1)];
        if self.all.mute || s.mute {
            return 0.0;
        }
        let db = (self.all.gain_db + s.gain_db).clamp(2.0 * GAIN_MIN_DB, 2.0 * GAIN_MAX_DB);
        let g = 10f32.powf(db / 20.0);
        if self.all.invert != s.invert { -g } else { g }
    }

    /// Runs one block: each channel times its gain, the gain moving on its ramp.
    ///
    /// Why: the Tap's rack worker and the browser's wasm call it for each block of a flow.
    pub fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]]) {
        if sample_rate == 0 || !self.insert {
            return;
        }
        let n = chans.len().min(MAX_CH);
        // A new rate or a new number of channels: the gains start where they are set (no ramp from nothing).
        if sample_rate != self.rate || self.now.len() != n {
            self.rate = sample_rate;
            self.now = (0..n).map(|c| self.target(c)).collect();
            self.to = self.now.clone();
            self.inc = vec![0.0; n];
            self.left = vec![0; n];
        }
        let ramp = ((RAMP_S * sample_rate as f32).round() as u32).max(1);
        for (c, ch) in chans.iter_mut().enumerate().take(n) {
            let t = self.target(c);
            if t != self.to[c] {
                // A new target: a straight line from where the gain is now, 10 ms long.
                self.to[c] = t;
                self.left[c] = ramp;
                self.inc[c] = (t - self.now[c]) / ramp as f32;
            }
            for x in ch.iter_mut() {
                if self.left[c] > 0 {
                    self.left[c] -= 1;
                    self.now[c] = if self.left[c] == 0 { self.to[c] } else { self.now[c] + self.inc[c] };
                }
                *x *= self.now[c];
            }
        }
    }

    /// Gives the settings (JSON). Why: the Tap's API, its racks.json and the XTM's face read them.
    pub fn settings(&self) -> Value {
        let p = self.picked_ref();
        json!({
            "insert": self.insert, "sel": self.sel, "gain_db": p.gain_db, "mute": p.mute, "invert": p.invert,
            "all_gain_db": self.all.gain_db, "all_mute": self.all.mute, "all_invert": self.all.invert,
            "ch_gain_db": self.ch.iter().map(|s| s.gain_db).collect::<Vec<_>>(),
            "ch_mute": self.ch.iter().map(|s| s.mute).collect::<Vec<_>>(),
            "ch_invert": self.ch.iter().map(|s| s.invert).collect::<Vec<_>>(),
        })
    }

    /// Changes settings. Everything is checked first: a bad value changes nothing. `sel` goes first, then the
    /// channels' lists, then GAIN / MUTE / Ø on the selection, whatever the order of the keys.
    ///
    /// Why: a load sets the whole saved map at once; GAIN must land on the channel that was selected.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let mut next = Trim { insert: self.insert, all: self.all, ch: self.ch, sel: self.sel, now: Vec::new(), to: Vec::new(), inc: Vec::new(), left: Vec::new(), rate: 0 };
        if let Some(v) = c.get("sel") {
            next.sel = num("sel", v, 0.0, MAX_CH as f32)?.round() as usize;
        }
        if let Some(v) = c.get("ch_gain_db") {
            for (i, g) in list("ch_gain_db", v, |x| num("ch_gain_db", x, GAIN_MIN_DB, GAIN_MAX_DB))?.into_iter().enumerate() { next.ch[i].gain_db = g; }
        }
        if let Some(v) = c.get("ch_mute") {
            for (i, m) in list("ch_mute", v, |x| flag("ch_mute", x))?.into_iter().enumerate() { next.ch[i].mute = m; }
        }
        if let Some(v) = c.get("ch_invert") {
            for (i, m) in list("ch_invert", v, |x| flag("ch_invert", x))?.into_iter().enumerate() { next.ch[i].invert = m; }
        }
        if let Some(v) = c.get("all_gain_db") { next.all.gain_db = num("all_gain_db", v, GAIN_MIN_DB, GAIN_MAX_DB)?; }
        if let Some(v) = c.get("all_mute") { next.all.mute = flag("all_mute", v)?; }
        if let Some(v) = c.get("all_invert") { next.all.invert = flag("all_invert", v)?; }
        for (k, v) in c {
            match k.as_str() {
                "sel" | "ch_gain_db" | "ch_mute" | "ch_invert" | "all_gain_db" | "all_mute" | "all_invert" => {}
                "insert" => next.insert = flag(k, v)?,
                "gain_db" => next.picked().gain_db = num(k, v, GAIN_MIN_DB, GAIN_MAX_DB)?,
                "mute" => next.picked().mute = flag(k, v)?,
                "invert" => next.picked().invert = flag(k, v)?,
                // read only: what the meters say
                "now_db" => {}
                _ => return Err(format!("M425 has no control '{k}'")),
            }
        }
        self.insert = next.insert;
        self.all = next.all;
        self.ch = next.ch;
        self.sel = next.sel;
        Ok(())
    }

    /// Gives the meters. Why: the face lights IN, MUTE and Ø, and shows the whole gain of the selection.
    pub fn meters(&self) -> Value {
        let p = self.picked_ref();
        let whole = if self.sel == 0 { self.all.gain_db } else { self.all.gain_db + p.gain_db };
        let muted = self.all.mute || p.mute;
        let flipped = if self.sel == 0 { self.all.invert } else { self.all.invert != p.invert };
        json!({"lamp": self.insert, "muted": muted, "inverted": flipped, "now_db": if muted { -120.0 } else { whole }})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(t: &mut Trim, v: Value) {
        t.set(v.as_object().unwrap()).unwrap();
    }

    /// Runs `x` (one channel per list) through in blocks of 64, as a host does; gives the output.
    fn run(t: &mut Trim, x: &[Vec<f32>]) -> Vec<Vec<f32>> {
        let mut out = x.to_vec();
        let len = x[0].len();
        let mut i = 0;
        while i < len {
            let e = (i + 64).min(len);
            let mut blk: Vec<&mut [f32]> = out.iter_mut().map(|c| &mut c[i..e]).collect();
            t.process(48000, &mut blk);
            i = e;
        }
        out
    }

    /// A noise-like test signal (fixed): no two samples alike, both signs.
    fn signal(n: usize, seed: u32) -> Vec<f32> {
        let mut s = seed;
        (0..n).map(|_| { s = s.wrapping_mul(1664525).wrapping_add(1013904223); (s >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0 }).collect()
    }

    #[test]
    fn polarity_inverts_sample_exact() {
        // Golden: Ø on channel 2 of 3, set before the first block: channel 2 is −x, the others x, every sample.
        let mut t = Trim::new();
        set(&mut t, json!({"sel": 2, "invert": true}));
        let x: Vec<Vec<f32>> = (0..3).map(|c| signal(4800, c + 1)).collect();
        let y = run(&mut t, &x);
        for i in 0..4800 {
            assert_eq!(y[0][i], x[0][i]);
            assert_eq!(y[1][i], -x[1][i], "sample {i}");
            assert_eq!(y[2][i], x[2][i]);
        }
        // Ø on ALL flips them all, channel 2 back to +x (after the 10 ms turn through zero).
        set(&mut t, json!({"sel": 0, "invert": true}));
        let y = run(&mut t, &x);
        for i in 480..4800 {
            assert_eq!((y[0][i], y[1][i], y[2][i]), (-x[0][i], x[1][i], -x[2][i]), "sample {i}");
        }
    }

    #[test]
    fn a_gain_change_ramps_over_10_ms_without_a_step() {
        // Golden: DC 1.0, gain 0 → −20 dB: a straight line from 1.0 to 0.1 over 480 samples (48 kHz), then 0.1.
        let mut t = Trim::new();
        let x = vec![vec![1.0f32; 2400]];
        run(&mut t, &x);
        set(&mut t, json!({"gain_db": -20.0}));
        let y = run(&mut t, &x);
        let step = (1.0 - 0.1) / 480.0;
        for (i, w) in y[0].windows(2).enumerate() {
            assert!((w[0] - w[1]).abs() <= step * 1.001 + 1e-6, "step {} at {i}", (w[0] - w[1]).abs());
        }
        assert!((y[0][0] - (1.0 - step)).abs() < 1e-5);
        assert!((y[0][239] - (1.0 - 240.0 * step)).abs() < 1e-4, "half way {}", y[0][239]);
        assert_eq!(y[0][479], 10f32.powf(-1.0));
        assert!(y[0][479..].iter().all(|&v| v == 10f32.powf(-1.0)));
    }

    #[test]
    fn mute_and_polarity_ramp_too() {
        // MUTE: down to exactly 0 in 10 ms, no sample jumps more than the ramp's step.
        let mut t = Trim::new();
        let x = vec![vec![1.0f32; 1440]];
        run(&mut t, &x);
        set(&mut t, json!({"mute": true}));
        let y = run(&mut t, &x);
        assert!(y[0].windows(2).all(|w| (w[0] - w[1]).abs() <= 1.0 / 480.0 + 1e-6));
        assert!(y[0][479..].iter().all(|&v| v == 0.0));
        // Ø from unmuted: +1 to −1 through zero in 10 ms.
        set(&mut t, json!({"mute": false}));
        run(&mut t, &x);
        set(&mut t, json!({"invert": true}));
        let y = run(&mut t, &x);
        let worst = y[0].windows(2).map(|w| (w[0] - w[1]).abs()).fold(0.0, f32::max);
        assert!(worst <= 2.0 / 480.0 * 1.001, "worst step {worst}"); // f32 sums: 0.1 % over the line at most
        assert!((y[0][239]).abs() < 0.01, "zero half way: {}", y[0][239]);
        assert_eq!(y[0][479], -1.0);
    }

    #[test]
    fn all_adds_to_each_channel_and_mutes_all() {
        let mut t = Trim::new();
        set(&mut t, json!({"sel": 1, "gain_db": 6.0}));
        set(&mut t, json!({"sel": 0, "gain_db": -6.0}));
        assert!((t.target(0) - 1.0).abs() < 1e-6);
        assert!((t.target(1) - 10f32.powf(-6.0 / 20.0)).abs() < 1e-6);
        set(&mut t, json!({"mute": true}));
        assert!((0..MAX_CH).all(|c| t.target(c) == 0.0));
        assert_eq!(t.meters()["muted"], json!(true));
    }

    #[test]
    fn settings_round_trip_whatever_the_key_order() {
        // A save, then a load into a new module: every channel and ALL come back, GAIN on the selected channel.
        let mut a = Trim::new();
        set(&mut a, json!({"sel": 3, "gain_db": -12.5, "invert": true}));
        set(&mut a, json!({"sel": 9, "mute": true}));
        set(&mut a, json!({"sel": 0, "gain_db": 2.0}));
        set(&mut a, json!({"sel": 3}));
        let saved = a.settings();
        let mut b = Trim::new();
        b.set(saved.as_object().unwrap()).unwrap();
        assert_eq!(b.settings(), saved);
        assert_eq!(b.all.gain_db, 2.0);
        assert_eq!(b.ch[2], Strip { gain_db: -12.5, mute: false, invert: true });
        assert!(b.ch[8].mute);
    }

    #[test]
    fn bad_values_change_nothing() {
        let mut t = Trim::new();
        let before = t.settings();
        assert!(t.set(json!({"gain_db": 25.0}).as_object().unwrap()).is_err());
        assert!(t.set(json!({"sel": 65}).as_object().unwrap()).is_err());
        assert!(t.set(json!({"mute": true, "colour": 1}).as_object().unwrap()).is_err());
        assert_eq!(t.settings(), before);
    }

    #[test]
    fn out_is_straight_through() {
        let mut t = Trim::new();
        set(&mut t, json!({"gain_db": -30.0, "insert": false}));
        let x = vec![signal(512, 7)];
        assert_eq!(run(&mut t, &x), x);
    }
}
