# Test: M425 Trim Module

## Automated

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

DSP (Digital Signal Processing), from the folder of this repository: `cargo test --manifest-path rust/Cargo.toml`.
The workspace of the Audio Tap excludes this crate, thus `cargo test -p wbs-m425` does not find it there. Known
answers:

- **polarity_inverts_sample_exact**: Ø on channel 2 of 3 gives −x on it, x on the others, every sample; Ø on ALL then
  flips all three (channel 2 back to +x) once the 10 ms turn is over.
- **a_gain_change_ramps_over_10_milliseconds_without_a_step**: DC 1.0, 0 → −20 dB at 48 kHz: a straight line to 0.1 over 480
  samples, no step larger than the line's, then exactly 0.1.
- **mute_and_polarity_ramp_too**: MUTE goes to exactly 0 in 10 ms; Ø goes +1 → −1 through zero in 10 ms.
- **all_adds_to_each_channel_and_mutes_all**, **settings_round_trip_whatever_the_key_order**,
  **bad_values_change_nothing**, **out_is_straight_through**.

The insert wrapper: `cargo test -p wbs-inserts` in Ward-Beck-Plugin-Core.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Trim.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM opened headless on DYNAMICS → TRIM
(ten modules, M425 shown, nothing spilling out of a module), and `/api/racks` when the Tap answers.

## By hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM, DYNAMICS → TRIM.

1. On an M425 pick a flow on the RECEIVER. The VU follows its output.
2. Turn GAIN: the gain screen follows to 0.5 dB; no click while turning.
3. ► to CH 2, press Ø: its lamp lights; on a stereo tone the sum of the two channels cancels.
4. ◄ back to ALL, press MUTE: every channel goes silent in 10 ms; the MUTE lamp lights on every channel.
5. IN off: straight through.
6. With a mouse, at ALL, unmuted, L at 0.00: one wheel notch up on the L screw. Its slot turns, the gain screen reads
   `L +0.01` and then the gain again. Drag it from end to end (2000 pixels, thus more than one drag): ten turns of the
   slot. Double-click: centre, 0.00. (A finger or pen opens the XTM's full-screen bar graph instead.)

## Last test by hand

Not recorded.
