// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Turns one channel down by 6 decibels and flips its polarity with the M425 Trim Module.

use wbs_m425::Trim;

fn main() {
    let mut trim = Trim::new();
    // `sel`: 0 = ALL, 1 … 64 = one channel; `gain_db` and `invert` go to that channel
    trim.set(serde_json::json!({"sel": 1, "gain_db": -6.0, "invert": true}).as_object().unwrap()).unwrap();
    let (mut left, mut right) = ([0.5_f32; 480], [0.5_f32; 480]);
    trim.process(48_000, &mut [&mut left, &mut right]);
    println!("left {:.3}, right {:.3}", left[479], right[479]);
    assert!((left[479] + 0.25).abs() < 0.001 && right[479] == 0.5);
}
