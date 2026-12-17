# Trim.WBSps.ca

The **M425 Trim Module** of the Ward-Beck XTM (PROCESSING → TRIM): gain, MUTE and polarity (Ø) on every channel of a
flow, 1 … 64, and on ALL of them, as an insert on any flow in the Audio Tap. A bucket of ten. New in 2026|59 (DSP audit of
2026-12-13, [issue #129](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/129); was TRM-1), numbered in the
M42x range beside the line amplifiers.

Purpose on a job: line up a feed, flip a microphone's polarity, mute a group of channels, without leaving the Tap.

## How to use

The steps are in [module.json](module.json). The keys work on the channel that the top screen shows. Use ALL for the whole
flow, and ◄ ► for one channel. Set the level with a tone: 0 VU is −20 dBFS. The trimmed sound is in the flow
`<source>.Trimmed`; pick that flow where you want it. With IN off the sound goes straight through.

## Controls

| Control | |
|---|---|
| ◄ screen ► | the channel the keys work on: ALL, CH 1 … CH 64 (red dot matrix) |
| gain screen | the channel's whole gain (ALL added), or MUTE |
| GAIN | −60 … +24 dB |
| MUTE, Ø | latching keys; their lamps light while the channel (or ALL) is muted / flipped |
| VU | the output, square VU (0 VU = −20 dBFS) |
| IN (the red key TRIM) | in / out (out: straight through) |

ALL is a master on the channels: its gain adds to each channel's, its MUTE mutes them all, its Ø flips them all. Every
change of a gain, MUTE or Ø runs as a straight line over 10 ms (the M457 PreMix's ramp), so nothing clicks and Ø turns
through zero; at the end of the ramp the gain is exact, so Ø at 0 dB gives −x sample for sample. Output flow
`<source>.Trimmed`.

## Reuse it

The crate `wbs-m425` needs only `serde_json`: no Tap, no XTM, no thread, no file. Make a `Trim`, give it settings with `set`
(a JSON map) and call `process` with each block, one slice for each channel, 1 … 64. The output is written over the
input. There is no delay. A wrong setting gives an error text and changes nothing.
[rust/examples/use_it.rs](rust/examples/use_it.rs) turns one channel down and flips it.

## Files

| Path | |
|---|---|
| [rust/src/lib.rs](rust/src/lib.rs) | `wbs-m425`: the DSP (`Trim`: process, settings, set, meters) and its known-answer tests |
| [rust/examples/use_it.rs](rust/examples/use_it.rs) | the smallest program that uses it |
| [web/M425.ts](web/M425.ts) | the face, as data for the XTM's `src/modules/insert-rack.ts` |
| [web/index.ts](web/index.ts) | the bucket of ten (`TRIM_FACES`, `TrimView`) |
| [web/trim.css](web/trim.css) | the channel picker |

[Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core) `inserts` wraps the crate as the
insert `M425` (the same DSP in the Tap's buckets and in the XTM's WebAssembly); the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) runs it (`apps/racks`, `/api/racks`),
where this repo is also mounted at `modules/Trim.WBSps.ca`.

## Test

Test procedure and link check: [TEST.md](TEST.md).

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
