// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M425 Trim Module (DSP (Digital Signal Processing) audit 2026-12-13, issue XTM.WBSps.ca#129; was TRM-1): line up a feed, flip a microphone's
//! polarity, mute a group of channels, in the Audio Tap.
//!
//! Every channel (1 … 64) has its own GAIN (−60 … +24 decibels), MUTE and Ø (polarity); ALL is a master on top of them
//! (its gain adds, its MUTE mutes every channel, its Ø flips every channel). Each channel's gain is one signed number,
//! ±10^(decibels/20) or 0, and every change of it (a turn, MUTE, Ø) runs as a straight line over 10 milliseconds, as the M457
//! PreMix's gains do (`SUB MODULE - PreMix.WBSps.ca/rust/src/worker.rs` RAMP_SECONDS): never a click, and Ø turns through zero. At
//! the end of a ramp the gain is the exact target, so a channel with Ø and 0 decibels gives the negated sample, sample for sample.
//!
//! FINE L and FINE R are two trimmers, ±1 decibel, added on top of GAIN: on a channel they work on the pair that holds it
//! (the odd channel is left, the even channel right); on ALL on every left and every right channel (user, 2026-12-25).
//!
//! Settings (JSON (JavaScript Object Notation), as every insert of Ward-Beck-Plugin-Core/inserts):
//! - `insert` IN / OUT (OUT: straight through)
//! - `sel` the channel the GAIN / MUTE / Ø keys work on: 0 = ALL, 1 … 64
//! - `gain_db`, `mute`, `invert` of the selected channel (or of ALL)
//! - `fine_left_db`, `fine_right_db` the trimmers of the selected pair (or of ALL)
//! - `ch_fine_db`, `all_fine_left_db`, `all_fine_right_db`: every trimmer, for a save and a load
//! - `ch_gain_db`, `ch_mute`, `ch_invert`: the 64 channels' own (lists), so a save and a load keep every channel
//!
//! Meters: `lamp` (IN), `muted` / `inverted` (lamps: the selected channel or ALL is muted / flipped), `now_db` (the
//! selected channel's whole gain now, ALL included).

use serde_json::{json, Map, Value};

/// The most channels a flow has. Why: the Tap's racks take 1 … 64 channels (wbs-rackio MAXIMUM_CHANNELS).
pub const MOST_CHANNELS: usize = 64;
/// The lowest GAIN, decibels. Why: the audit's item 2.6 ("GAIN −60 … +24 dB").
pub const GAIN_LOWEST_DECIBELS: f32 = -60.0;
/// The highest GAIN, decibels.
pub const GAIN_HIGHEST_DECIBELS: f32 = 24.0;
/// The most a FINE trimmer adds or takes away, decibels. Why: a fine adjustment beside the coarse GAIN.
pub const FINE_MOST_DECIBELS: f32 = 1.0;
/// The time of every gain change, seconds. Why: the M457 PreMix's 10 millisecond ramp; the issue's "gain changes ramp without a step".
pub const RAMP_SECONDS: f32 = 0.01;

/// One channel's (or ALL's) controls. Why: ALL and the 64 channels have the same three.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Strip {
    gain_decibels: f32,
    mute: bool,
    invert: bool,
}

impl Strip {
    /// Unity, on, not flipped. Why: a new module changes nothing until it is set.
    const UNITY: Strip = Strip { gain_decibels: 0.0, mute: false, invert: false };
}

/// The M425: ALL, the 64 channels, the selection and the gains on their ramps.
pub struct Trim {
    insert: bool,
    all: Strip,
    channels: [Strip; MOST_CHANNELS],
    /// ALL's FINE trimmers (left, right) and each channel's own, decibels.
    all_fine: [f32; 2],
    fine: [f32; MOST_CHANNELS],
    selected: usize,
    /// Per channel: the gain now, the gain it goes to, the step per sample and the samples left on the ramp.
    now: Vec<f32>,
    to: Vec<f32>,
    increment: Vec<f32>,
    left: Vec<u32>,
    rate: u32,
}

impl Default for Trim {
    fn default() -> Self {
        Trim::new()
    }
}

/// Reads a number in `lowest … highest`. Why: every insert refuses a value out of its range (the Tap's API
/// (Application Programming Interface) says why).
fn number(key: &str, value: &Value, lowest: f32, highest: f32) -> Result<f32, String> {
    let read = value.as_f64().ok_or_else(|| format!("{key} must be a number"))? as f32;
    if !(lowest..=highest).contains(&read) {
        return Err(format!("{key} {read} is outside {lowest} … {highest}"));
    }
    Ok(read)
}

/// Reads a flag. Why: the keys are true / false.
fn flag(key: &str, value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or_else(|| format!("{key} must be true or false"))
}

/// Reads a list of up to 64 values with `each`. Why: the channels' own settings come back as lists from a save.
fn list<Item>(key: &str, value: &Value, each: impl Fn(&Value) -> Result<Item, String>) -> Result<Vec<Item>, String> {
    let values = value.as_array().ok_or_else(|| format!("{key} must be a list"))?;
    if values.len() > MOST_CHANNELS {
        return Err(format!("{key} has {} values, at most {MOST_CHANNELS}", values.len()));
    }
    values.iter().map(each).collect()
}

impl Trim {
    /// A trim at unity on every channel, IN. Why: Plugin-Core's ModuleDef makes each new rack module with it.
    pub fn new() -> Trim {
        Trim { insert: true, all: Strip::UNITY, channels: [Strip::UNITY; MOST_CHANNELS], all_fine: [0.0; 2], fine: [0.0; MOST_CHANNELS], selected: 0, now: Vec::new(), to: Vec::new(), increment: Vec::new(), left: Vec::new(), rate: 0 }
    }

    /// The strip the keys work on (ALL or one channel). Why: GAIN / MUTE / Ø follow the selection.
    fn picked(&mut self) -> &mut Strip {
        if self.selected == 0 { &mut self.all } else { &mut self.channels[self.selected - 1] }
    }
    fn picked_strip(&self) -> &Strip {
        if self.selected == 0 { &self.all } else { &self.channels[self.selected - 1] }
    }

    /// Gives the FINE trimmers (left, right) of the selection: ALL's, or those of the pair that holds the channel.
    fn picked_fine(&self) -> [f32; 2] {
        if self.selected == 0 {
            return self.all_fine;
        }
        let left = (self.selected - 1) / 2 * 2;
        [self.fine[left], self.fine[left + 1]]
    }

    /// Gives channel `channel`'s signed gain as set: 0 when muted, else ±10^((ALL + channel decibels)/20).
    ///
    /// Why: one signed number per channel lets MUTE and Ø ramp the same way as GAIN.
    pub fn target(&self, channel: usize) -> f32 {
        let strip = self.channels[channel.min(MOST_CHANNELS - 1)];
        if self.all.mute || strip.mute {
            return 0.0;
        }
        let channel = channel.min(MOST_CHANNELS - 1);
        let decibels = (self.all.gain_decibels + strip.gain_decibels).clamp(2.0 * GAIN_LOWEST_DECIBELS, 2.0 * GAIN_HIGHEST_DECIBELS) + self.all_fine[channel % 2] + self.fine[channel];
        let gain = 10f32.powf(decibels / 20.0);
        if self.all.invert != strip.invert { -gain } else { gain }
    }

    /// Runs one block: each channel times its gain, the gain moving on its ramp.
    ///
    /// Why: the Tap's rack worker and the browser's WebAssembly call it for each block of a flow.
    pub fn process(&mut self, sample_rate: u32, channel_samples: &mut [&mut [f32]]) {
        if sample_rate == 0 || !self.insert {
            return;
        }
        let channel_count = channel_samples.len().min(MOST_CHANNELS);
        // A new rate or a new number of channels: the gains start where they are set (no ramp from nothing).
        if sample_rate != self.rate || self.now.len() != channel_count {
            self.rate = sample_rate;
            self.now = (0..channel_count).map(|channel| self.target(channel)).collect();
            self.to = self.now.clone();
            self.increment = vec![0.0; channel_count];
            self.left = vec![0; channel_count];
        }
        let ramp = ((RAMP_SECONDS * sample_rate as f32).round() as u32).max(1);
        for (channel, samples) in channel_samples.iter_mut().enumerate().take(channel_count) {
            let target = self.target(channel);
            if target != self.to[channel] {
                // A new target: a straight line from where the gain is now, 10 milliseconds long.
                self.to[channel] = target;
                self.left[channel] = ramp;
                self.increment[channel] = (target - self.now[channel]) / ramp as f32;
            }
            for sample in samples.iter_mut() {
                if self.left[channel] > 0 {
                    self.left[channel] -= 1;
                    self.now[channel] = if self.left[channel] == 0 { self.to[channel] } else { self.now[channel] + self.increment[channel] };
                }
                *sample *= self.now[channel];
            }
        }
    }

    /// Gives the settings (JSON). Why: the Tap's API, its racks.json and the XTM (Ward-Beck XTM console)'s face
    /// read them.
    pub fn settings(&self) -> Value {
        let picked = self.picked_strip();
        let [fine_left, fine_right] = self.picked_fine();
        json!({
            "fine_left_db": fine_left, "fine_right_db": fine_right, "all_fine_left_db": self.all_fine[0], "all_fine_right_db": self.all_fine[1], "ch_fine_db": self.fine.to_vec(),
            "insert": self.insert, "sel": self.selected, "gain_db": picked.gain_decibels, "mute": picked.mute, "invert": picked.invert,
            "all_gain_db": self.all.gain_decibels, "all_mute": self.all.mute, "all_invert": self.all.invert,
            "ch_gain_db": self.channels.iter().map(|strip| strip.gain_decibels).collect::<Vec<_>>(),
            "ch_mute": self.channels.iter().map(|strip| strip.mute).collect::<Vec<_>>(),
            "ch_invert": self.channels.iter().map(|strip| strip.invert).collect::<Vec<_>>(),
        })
    }

    /// Changes settings. Everything is checked first: a bad value changes nothing. `sel` goes first, then the
    /// channels' lists, then GAIN / MUTE / Ø on the selection, whatever the order of the keys.
    ///
    /// Why: a load sets the whole saved map at once; GAIN must land on the channel that was selected.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let mut next = Trim { insert: self.insert, all: self.all, channels: self.channels, all_fine: self.all_fine, fine: self.fine, selected: self.selected, now: Vec::new(), to: Vec::new(), increment: Vec::new(), left: Vec::new(), rate: 0 };
        if let Some(value) = changes.get("sel") {
            next.selected = number("sel", value, 0.0, MOST_CHANNELS as f32)?.round() as usize;
        }
        if let Some(value) = changes.get("ch_gain_db") {
            for (channel, gain) in list("ch_gain_db", value, |item| number("ch_gain_db", item, GAIN_LOWEST_DECIBELS, GAIN_HIGHEST_DECIBELS))?.into_iter().enumerate() { next.channels[channel].gain_decibels = gain; }
        }
        if let Some(value) = changes.get("ch_mute") {
            for (channel, mute) in list("ch_mute", value, |item| flag("ch_mute", item))?.into_iter().enumerate() { next.channels[channel].mute = mute; }
        }
        if let Some(value) = changes.get("ch_invert") {
            for (channel, invert) in list("ch_invert", value, |item| flag("ch_invert", item))?.into_iter().enumerate() { next.channels[channel].invert = invert; }
        }
        if let Some(value) = changes.get("all_gain_db") { next.all.gain_decibels = number("all_gain_db", value, GAIN_LOWEST_DECIBELS, GAIN_HIGHEST_DECIBELS)?; }
        if let Some(value) = changes.get("all_mute") { next.all.mute = flag("all_mute", value)?; }
        if let Some(value) = changes.get("all_invert") { next.all.invert = flag("all_invert", value)?; }
        let fine = |key: &str, value: &Value| number(key, value, -FINE_MOST_DECIBELS, FINE_MOST_DECIBELS);
        if let Some(value) = changes.get("ch_fine_db") {
            for (channel, decibels) in list("ch_fine_db", value, |item| fine("ch_fine_db", item))?.into_iter().enumerate() { next.fine[channel] = decibels; }
        }
        if let Some(value) = changes.get("all_fine_left_db") { next.all_fine[0] = fine("all_fine_left_db", value)?; }
        if let Some(value) = changes.get("all_fine_right_db") { next.all_fine[1] = fine("all_fine_right_db", value)?; }
        for (side, key) in ["fine_left_db", "fine_right_db"].into_iter().enumerate() {
            let Some(value) = changes.get(key) else { continue };
            let decibels = fine(key, value)?;
            if next.selected == 0 { next.all_fine[side] = decibels; } else { next.fine[(next.selected - 1) / 2 * 2 + side] = decibels; }
        }
        for (key, value) in changes {
            match key.as_str() {
                "sel" | "ch_fine_db" | "all_fine_left_db" | "all_fine_right_db" | "fine_left_db" | "fine_right_db" | "ch_gain_db" | "ch_mute" | "ch_invert" | "all_gain_db" | "all_mute" | "all_invert" => {}
                "insert" => next.insert = flag(key, value)?,
                "gain_db" => next.picked().gain_decibels = number(key, value, GAIN_LOWEST_DECIBELS, GAIN_HIGHEST_DECIBELS)?,
                "mute" => next.picked().mute = flag(key, value)?,
                "invert" => next.picked().invert = flag(key, value)?,
                // read only: what the meters say
                "now_db" => {}
                _ => return Err(format!("M425 has no control '{key}'")),
            }
        }
        self.insert = next.insert;
        self.all = next.all;
        self.channels = next.channels;
        self.all_fine = next.all_fine;
        self.fine = next.fine;
        self.selected = next.selected;
        Ok(())
    }

    /// Gives the meters. Why: the face lights IN, MUTE and Ø, and shows the whole gain of the selection.
    pub fn meters(&self) -> Value {
        let picked = self.picked_strip();
        let whole = if self.selected == 0 { self.all.gain_decibels } else { self.all.gain_decibels + picked.gain_decibels };
        let muted = self.all.mute || picked.mute;
        let flipped = if self.selected == 0 { self.all.invert } else { self.all.invert != picked.invert };
        json!({"lamp": self.insert, "muted": muted, "inverted": flipped, "now_db": if muted { -120.0 } else { whole }})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(trim: &mut Trim, changes: Value) {
        trim.set(changes.as_object().unwrap()).unwrap();
    }

    /// Runs `input` (one channel per list) through in blocks of 64, as a host does; gives the output.
    fn run(trim: &mut Trim, input: &[Vec<f32>]) -> Vec<Vec<f32>> {
        let mut output = input.to_vec();
        let length = input[0].len();
        let mut start = 0;
        while start < length {
            let end = (start + 64).min(length);
            let mut block: Vec<&mut [f32]> = output.iter_mut().map(|channel| &mut channel[start..end]).collect();
            trim.process(48000, &mut block);
            start = end;
        }
        output
    }

    /// A noise-like test signal (fixed): no two samples alike, both signs.
    fn signal(sample_count: usize, seed: u32) -> Vec<f32> {
        let mut state = seed;
        (0..sample_count).map(|_| { state = state.wrapping_mul(1664525).wrapping_add(1013904223); (state >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0 }).collect()
    }

    #[test]
    fn polarity_inverts_sample_exact() {
        // Golden: Ø on channel 2 of 3, set before the first block: channel 2 is the negated input, the others the input, every sample.
        let mut trim = Trim::new();
        set(&mut trim, json!({"sel": 2, "invert": true}));
        let input: Vec<Vec<f32>> = (0..3).map(|channel| signal(4800, channel + 1)).collect();
        let output = run(&mut trim, &input);
        for index in 0..4800 {
            assert_eq!(output[0][index], input[0][index]);
            assert_eq!(output[1][index], -input[1][index], "sample {index}");
            assert_eq!(output[2][index], input[2][index]);
        }
        // Ø on ALL flips them all, channel 2 back to the input (after the 10 millisecond turn through zero).
        set(&mut trim, json!({"sel": 0, "invert": true}));
        let output = run(&mut trim, &input);
        for index in 480..4800 {
            assert_eq!((output[0][index], output[1][index], output[2][index]), (-input[0][index], input[1][index], -input[2][index]), "sample {index}");
        }
    }

    #[test]
    fn a_gain_change_ramps_over_10_milliseconds_without_a_step() {
        // Golden: DC (Direct Current) 1.0, gain 0 → −20 decibels: a straight line from 1.0 to 0.1 over 480 samples (48 kilohertz), then 0.1.
        let mut trim = Trim::new();
        let input = vec![vec![1.0f32; 2400]];
        run(&mut trim, &input);
        set(&mut trim, json!({"gain_db": -20.0}));
        let output = run(&mut trim, &input);
        let step = (1.0 - 0.1) / 480.0;
        for (index, pair) in output[0].windows(2).enumerate() {
            assert!((pair[0] - pair[1]).abs() <= step * 1.001 + 1e-6, "step {} at {index}", (pair[0] - pair[1]).abs());
        }
        assert!((output[0][0] - (1.0 - step)).abs() < 1e-5);
        assert!((output[0][239] - (1.0 - 240.0 * step)).abs() < 1e-4, "half way {}", output[0][239]);
        assert_eq!(output[0][479], 10f32.powf(-1.0));
        assert!(output[0][479..].iter().all(|&sample| sample == 10f32.powf(-1.0)));
    }

    #[test]
    fn mute_and_polarity_ramp_too() {
        // MUTE: down to exactly 0 in 10 milliseconds, no sample jumps more than the ramp's step.
        let mut trim = Trim::new();
        let input = vec![vec![1.0f32; 1440]];
        run(&mut trim, &input);
        set(&mut trim, json!({"mute": true}));
        let output = run(&mut trim, &input);
        assert!(output[0].windows(2).all(|pair| (pair[0] - pair[1]).abs() <= 1.0 / 480.0 + 1e-6));
        assert!(output[0][479..].iter().all(|&sample| sample == 0.0));
        // Ø from unmuted: +1 to −1 through zero in 10 milliseconds.
        set(&mut trim, json!({"mute": false}));
        run(&mut trim, &input);
        set(&mut trim, json!({"invert": true}));
        let output = run(&mut trim, &input);
        let worst = output[0].windows(2).map(|pair| (pair[0] - pair[1]).abs()).fold(0.0, f32::max);
        assert!(worst <= 2.0 / 480.0 * 1.001, "worst step {worst}"); // f32 sums: 0.1 % over the line at most
        assert!((output[0][239]).abs() < 0.01, "zero half way: {}", output[0][239]);
        assert_eq!(output[0][479], -1.0);
    }

    #[test]
    fn all_adds_to_each_channel_and_mutes_all() {
        let mut trim = Trim::new();
        set(&mut trim, json!({"sel": 1, "gain_db": 6.0}));
        set(&mut trim, json!({"sel": 0, "gain_db": -6.0}));
        assert!((trim.target(0) - 1.0).abs() < 1e-6);
        assert!((trim.target(1) - 10f32.powf(-6.0 / 20.0)).abs() < 1e-6);
        set(&mut trim, json!({"mute": true}));
        assert!((0..MOST_CHANNELS).all(|channel| trim.target(channel) == 0.0));
        assert_eq!(trim.meters()["muted"], json!(true));
    }

    #[test]
    fn settings_round_trip_whatever_the_key_order() {
        // A save, then a load into a new module: every channel and ALL come back, GAIN on the selected channel.
        let mut saved_trim = Trim::new();
        set(&mut saved_trim, json!({"sel": 3, "gain_db": -12.5, "invert": true}));
        set(&mut saved_trim, json!({"sel": 9, "mute": true}));
        set(&mut saved_trim, json!({"sel": 0, "gain_db": 2.0}));
        set(&mut saved_trim, json!({"sel": 3}));
        let saved = saved_trim.settings();
        let mut loaded_trim = Trim::new();
        loaded_trim.set(saved.as_object().unwrap()).unwrap();
        assert_eq!(loaded_trim.settings(), saved);
        assert_eq!(loaded_trim.all.gain_decibels, 2.0);
        assert_eq!(loaded_trim.channels[2], Strip { gain_decibels: -12.5, mute: false, invert: true });
        assert!(loaded_trim.channels[8].mute);
    }

    #[test]
    fn fine_trimmers_work_on_left_and_right() {
        // Channel 4: the pair 3 and 4; L is channel 3, R channel 4. ALL: every left and every right channel.
        let mut trim = Trim::new();
        set(&mut trim, json!({"sel": 4, "fine_left_db": 0.5, "fine_right_db": -0.25}));
        set(&mut trim, json!({"sel": 0, "fine_left_db": 0.1}));
        assert!((trim.target(2) - 10f32.powf(0.6 / 20.0)).abs() < 1e-6);
        assert!((trim.target(3) - 10f32.powf(-0.25 / 20.0)).abs() < 1e-6);
        assert!((trim.target(0) - 10f32.powf(0.1 / 20.0)).abs() < 1e-6);
        assert!((trim.target(1) - 1.0).abs() < 1e-6);
        let mut loaded = Trim::new();
        loaded.set(trim.settings().as_object().unwrap()).unwrap();
        assert_eq!(loaded.settings(), trim.settings());
        assert!(trim.set(json!({"fine_left_db": 2.0}).as_object().unwrap()).is_err());
    }

    #[test]
    fn bad_values_change_nothing() {
        let mut trim = Trim::new();
        let before = trim.settings();
        assert!(trim.set(json!({"gain_db": 25.0}).as_object().unwrap()).is_err());
        assert!(trim.set(json!({"sel": 65}).as_object().unwrap()).is_err());
        assert!(trim.set(json!({"mute": true, "colour": 1}).as_object().unwrap()).is_err());
        assert_eq!(trim.settings(), before);
    }

    #[test]
    fn out_is_straight_through() {
        let mut trim = Trim::new();
        set(&mut trim, json!({"gain_db": -30.0, "insert": false}));
        let input = vec![signal(512, 7)];
        assert_eq!(run(&mut trim, &input), input);
    }
}
