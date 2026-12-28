# Block diagrams: Trim.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M425 Trim Module

Read from: [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| INPUT | input | Planar audio of the flow, processed in place | – |
| CHAIN ON | switch | Insert off in the chain: the whole insert is bypassed, pre and post stage included | `racks/m425/on` |
| PRE GAIN | gain | Host pre stage (Ward-Beck-Plugin-Core): -20 to +40 dB | `racks/m425/pre_gain_db` |
| DRIVE IN | dynamics | Soft clip tanh(k x) / tanh(k), k = drive % / 10; none at 0 % | `racks/m425/pre_drive` |
| IN | switch | IN out: straight through | `racks/m425/insert` |
| CHANNEL SELECT | control | SEL 0 = ALL, 1 to 64 = one channel: GAIN, MUTE and polarity act on it | `racks/m425/sel` |
| STRIP SETTINGS | store | Channel and ALL gain -60 to +24 dB, mute, polarity invert; FINE trimmers +/-1 dB | `racks/m425/gain_db` `racks/m425/mute` `racks/m425/invert` `racks/m425/all_gain_db` `racks/m425/all_mute` `racks/m425/all_invert` |
| 10 MS RAMP | control | One signed gain per channel; each change is a straight line 10 ms long | – |
| CHANNEL GAIN | gain | Channel times its signed gain (mute = 0, invert = negative), up to 64 channels | – |
| STATUS | meter | IN, MUTE and polarity lamps; whole gain of the selection (FINE not included) | – |
| DRIVE OUT | dynamics | The same soft clip after the module | `racks/m425/out_drive` |
| OUTPUT TRIM | gain | Host post stage: -20 to +20 dB | `racks/m425/out_db` |
| OUTPUT | output | The flow after the insert | – |
