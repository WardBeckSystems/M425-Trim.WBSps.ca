# M425-Trim.WBSps.ca

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M425 Trim Module

```mermaid
flowchart LR
    M425__input(["INPUT"])
    M425__chain_on{{"CHAIN ON"}}
    M425__pre_gain[/"PRE GAIN"\]
    M425__drive_in["DRIVE IN"]
    M425__in_switch{{"IN"}}
    M425__select[["CHANNEL SELECT"]]
    M425__strips[("STRIP SETTINGS")]
    M425__ramp[["10 MS RAMP"]]
    M425__gain[/"CHANNEL GAIN"\]
    M425__meter>"STATUS"]
    M425__drive_out["DRIVE OUT"]
    M425__trim_out[/"OUTPUT TRIM"\]
    M425__output(["OUTPUT"])
    M425__input --> M425__chain_on
    M425__chain_on --> M425__pre_gain
    M425__pre_gain --> M425__drive_in
    M425__drive_in --> M425__in_switch
    M425__in_switch --> M425__gain
    M425__select -.-> M425__strips
    M425__strips -.-> M425__ramp
    M425__strips -.-> M425__meter
    M425__ramp -.-> M425__gain
    M425__gain --> M425__drive_out
    M425__drive_out --> M425__trim_out
    M425__trim_out --> M425__output
    M425__chain_on --> M425__output
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M425 Trim Module** | GAIN, MUTE AND POLARITY | [#trim](https://xtm.wbsps.ca/#trim) | new module | [wbs-m425](https://github.com/WardBeckSystems/M425-Trim.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The **M425 Trim Module** of the Ward-Beck XTM (DYNAMICS → TRIM): gain, MUTE and polarity (Ø) on every channel of a
flow, 1 … 64, and on ALL of them, as an insert on any flow in the Audio Tap. A bucket of ten. New in 2026|59 (DSP audit of
2026-12-13, [issue #129](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/129); was TRM-1), numbered in the
M42x range beside the line amplifiers.

Purpose on a job: line up a feed, flip a microphone's polarity, mute a group of channels, without leaving the Tap.

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M425 Trim Module

#### What it is for

The M425 lines up the level of a flow before the next module gets it. Use it when a feed is too loud or too quiet, or when one microphone has the wrong polarity. It can also mute a group of channels.

#### How it works

The Audio Tap runs the M425 as an insert on one flow of 1 to 64 channels. The trimmed sound goes into a new flow, named after the source with .Trimmed at the end; the source flow does not change. The keys and knobs work on the channel that the top screen shows. ALL is a master: its gain adds to the gain of each channel, its MUTE mutes all of them and its Ø flips all of them. Each change takes 10 ms, so you hear no click.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. |
| 2 | **◄ and ►** | Select the channel that the other controls work on: ALL, then CH 1 to CH 64. The top screen shows the selection. |
| 3 | **Gain screen** | Shows the whole gain of the selected channel, with the gain of ALL added. It shows MUTE when the channel is muted, and the value of L or R while you turn that trimmer. |
| 4 | **GAIN** | Sets the gain from −60 to +24 dB. It starts at 0 dB. A double-click sets it back. |
| 5 | **L** | Adds a fine gain to the left channel of the selected pair, or to all left channels at ALL. The range is ±1 dB in steps of 0.01 dB. A double-click centres it. |
| 6 | **R** | Does the same for the right channel. |
| 7 | **MUTE** | Silences the selected channel. The key stays in. The red lamp above it lights while the channel, or ALL, is muted. |
| 8 | **Ø** | Flips the polarity of the selected channel. The amber lamp above it lights while the channel is flipped. |
| 9 | **VU meter** | Shows the level of the output. 0 VU is −20 dBFS. |
| 10 | **IN** | Puts the module in or out. Its lamp lights while the module works. When it is out, the sound goes straight through. |

#### How to line up a feed with a tone

1. Ask the sender for a steady tone at the line-up level.
2. Push the bottom screw, pick the feed at RECEIVER, then push the screw again.
3. Push IN until its lamp lights.
4. Step with ◄ or ► until the top screen shows ALL.
5. Turn GAIN until the VU meter reads 0 VU.
6. Turn L or R when the two sides differ by less than 1 dB.

**Result:** The needle stands at 0 VU, which is −20 dBFS, and the gain screen shows the correction.

#### How to correct a microphone that is out of polarity

1. Listen to the two microphones in mono.
2. Step with ► to the channel of the second microphone.
3. Push Ø and listen again.
4. Keep the position of Ø that has more bass.

**Result:** The amber lamp shows a flipped channel, and the mono sum is full.

#### How to use the trimmed sound in another module

1. Go to the module that must take the sound.
2. Open its RECEIVER list.
3. Pick the flow that has the name of your source and .Trimmed at the end.

**Result:** The other module hears the flow with your gain, MUTE and Ø.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| GAIN turns, but the sound does not change. | You listen to the source flow, or IN is out. | Pick the .Trimmed flow at the listener, and push IN until its lamp lights. |
| The gain screen shows MUTE, but the MUTE key of the channel is not in. | ALL is muted, and ALL is a master on each channel. | Step to ALL and push MUTE. |
| The face is dark and nothing moves. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

#### Good to know

- The bucket has ten M425 modules. Each one works on its own flow.
- A finger or a pen on L or R opens a bar graph over the whole screen. Touch again to set the value.
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M425 Trim Module" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: TRIM in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M425 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#trim](https://xtm.wbsps.ca/#trim). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. PICK a channel, or ALL.
5. TURN GAIN to line up the level.
6. PUSH Ø to flip the polarity.
7. WATCH the VU. 0 VU is −20 dBFS.
<!-- /made:use -->

The steps are in [module.json](module.json). The keys work on the channel that the top screen shows. Use ALL for the whole
flow, and ◄ ► for one channel. Set the level with a tone: 0 VU is −20 dBFS. The trimmed sound is in the flow
`<source>.Trimmed`; pick that flow where you want it. With IN off the sound goes straight through.

## Controls

| Control | |
|---|---|
| ◄ screen ► | the channel the keys work on: ALL, CH 1 … CH 64 (red dot matrix) |
| gain screen | the channel's whole gain (ALL added), or MUTE |
| GAIN | −60 … +24 dB |
| L, R (ten-turn trimmer pots) | fine gain of the left and right channel, ±1 dB in steps of 0.01 dB. With a mouse, drag or wheel turns the screw and double-click centres it. A finger or pen opens the XTM's full-screen bar graph instead (touch again to set the value). The gain screen shows the value while it turns, and for 1.5 s after the last change |
| MUTE, Ø | latching keys; their lamps light while the channel (or ALL) is muted / flipped |
| VU | the output, square VU (0 VU = −20 dBFS) |
| IN (the red key TRIM) | in / out (out: straight through) |

ALL is a master on the channels: its gain adds to each channel's, its MUTE mutes them all, its Ø flips them all. Every
change of a gain, MUTE or Ø runs as a straight line over 10 ms (the M457 PreMix's ramp), so nothing clicks and Ø turns
through zero; at the end of the ramp the gain is exact, so Ø at 0 dB gives −x sample for sample. Output flow
`<source>.Trimmed`.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M425 | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M425 | out | `wbs-rack-m425`, named `<source>.Trimmed` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m425/gain_db` is `GetRacksM425GainDb` and `SetRacksM425GainDb`; by OSC, the address `/racks/m425/gain_db`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M425.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M425",
  "module": "M425",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "sel": 0,
    "gain_db": 0,
    "mute": false,
    "invert": false,
    "all_gain_db": 0,
    "all_mute": false,
    "all_invert": false,
    "…": "7 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M425","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M425","settings":{"gain_db":0}}'
curl -s localhost:8467/api/racks -d '{"id":"M425","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m425/on` | M425 · IN | bool | true, false | – | – | get, set |
| `racks/m425/insert` | M425 · INSERT | bool | true, false | – | – | get, set |
| `racks/m425/sel` | M425 · SEL | number | 0 … 64 | – | 1 | get, set |
| `racks/m425/gain_db` | M425 · GAIN DB | number | −60 … 24 | – | – | get, set |
| `racks/m425/mute` | M425 · MUTE | bool | true, false | – | – | get, set |
| `racks/m425/invert` | M425 · INVERT | bool | true, false | – | – | get, set |
| `racks/m425/all_gain_db` | M425 · ALL GAIN DB | number | – | – | – | get, set |
| `racks/m425/all_mute` | M425 · ALL MUTE | bool | true, false | – | – | get, set |
| `racks/m425/all_invert` | M425 · ALL INVERT | bool | true, false | – | – | get, set |
| `racks/m425/pre_gain_db` | M425 · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m425/pre_drive` | M425 · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m425/out_drive` | M425 · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m425/out_db` | M425 · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-m425`](https://github.com/WardBeckSystems/M425-Trim.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const MOST_CHANNELS: usize = 64` | The most channels a flow has. |
| `const GAIN_LOWEST_DECIBELS: f32 = -60.0` | The lowest GAIN, decibels. |
| `const GAIN_HIGHEST_DECIBELS: f32 = 24.0` | The highest GAIN, decibels. |
| `const RAMP_SECONDS: f32 = 0.01` | The time of every gain change, seconds. |
| `struct Trim` | The M425: ALL, the 64 channels, the selection and the gains on their ramps. |
| `fn new() -> Trim` (`Trim`) | A trim at unity on every channel, IN. |
| `fn target(&self, channel: usize) -> f32` (`Trim`) | Gives channel `channel`'s signed gain as set: 0 when muted, else ±10^((ALL + channel decibels)/20). |
| `fn process(&mut self, sample_rate: u32, channel_samples: &mut [&mut [f32]])` (`Trim`) | Runs one block: each channel times its gain, the gain moving on its ramp. |
| `fn settings(&self) -> Value` (`Trim`) | Gives the settings (JSON). |
| `fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String>` (`Trim`) | Changes settings. |
| `fn meters(&self) -> Value` (`Trim`) | Gives the meters. |

Insert id: `M425`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`, `muted`, `inverted`, `now_db`.

### Face

| Export | File | What it is |
|---|---|---|
| `trimModuleFace(id)` | [web/M425.ts](web/M425.ts) | Makes an M425 face with id `id`. |
| `const TRIM_FACES` | [web/index.ts](web/index.ts) | All the faces of the TRIM bucket, in bucket order. |
| `class TrimView` | [web/index.ts](web/index.ts) | The TRIM view. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `sel`, `gain_db`, `mute`, `invert`, `insert`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-ir-key`, `data-ir-kind`, `data-ir-max`, `data-ir-min`, `data-ir-mod`, `data-ir-step`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-m425 = { git = "https://github.com/WardBeckSystems/M425-Trim.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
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
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-m425` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M425` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a face**: the XTM mounts this repo as `Trim.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/app.ts`):

  ```ts
  mountLazy(trimStageElement, () => import('../Trim.WBSps.ca/web'), (loaded, element) => new loaded.TrimView(element).build());
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

The crate `wbs-m425` needs only `serde_json`: no Tap, no XTM, no thread, no file. Make a `Trim`, give it settings with `set`
(a JSON map) and call `process` with each block, one slice for each channel, 1 … 64. The output is written over the
input. There is no delay. A wrong setting gives an error text and changes nothing.
[rust/examples/use_it.rs](rust/examples/use_it.rs) turns one channel down and flips it.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Trim.WBSps.ca
```
<!-- /made:test -->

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

## MIDI 2.0

The draft profile is [midi/README.md](midi/README.md) and [midi/profile.json](midi/profile.json) (generated). The
paths of this module start with `racks/m425/`. The profile is for the whole `racks` plugin (bucket CONTROL, profile
`7D 00 00 13 01`), thus it also lists the other inserts. MIDI means Musical Instrument Digital Interface.

## Install and deploy

This repository does not install alone. The DSP (Digital Signal Processing) goes to the Audio Tap through the
`wbs-inserts` crate of Ward-Beck-Plugin-Core, which takes `wbs-m425` by its git URL (Uniform Resource Locator).

- **In the WBSps.ca workspace:** Cargo uses the local clone. Build the Audio Tap and start the new Tap.
- **Outside it:** push the change, run `cargo update -p wbs-m425` in the Audio Tap, then build.
- **Face and browser DSP:** the XTM build (`npm run build` in the XTM) contains them. The XTM maintainer publishes
  the XTM with `python3 deploy.py`.

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
