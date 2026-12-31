# MIDI 2.0 profile: Trim.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `midi2_profiles.py` of the site building tools; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## racks (bucket CONTROL, 19)

Profile `7D 00 00 13 01`. Resources: ResourceList, DeviceInfo, X-State, X-ParameterList, X-Blocks, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

The order is that of every control protocol of the Tap: the inputs, then the named parameters, then bare numbered controls.

### Inputs (source connected, signal state, level)

| Parameter | Kind |
|---|---|
| `inputs/racks/mN-read-N/source` | text |
| `inputs/racks/mN-read-N/state` | enum |
| `inputs/racks/mN-read-N/level_db` | number |

### Parameters

| Parameter | Kind |
|---|---|
| `racks/m425/all_fine_left_db` | number |
| `racks/m425/all_fine_right_db` | number |
| `racks/m425/all_gain_db` | number |
| `racks/m425/all_invert` | bool |
| `racks/m425/all_mute` | bool |
| `racks/m425/fine_left_db` | number |
| `racks/m425/fine_right_db` | number |
| `racks/m425/gain_db` | number |
| `racks/m425/insert` | bool |
| `racks/m425/invert` | bool |
| `racks/m425/mute` | bool |
| `racks/m425/on` | bool |
| `racks/m425/out_db` | number |
| `racks/m425/out_drive` | number |
| `racks/m425/pre_drive` | number |
| `racks/m425/pre_gain_db` | number |
| `racks/m425/sel` | number |

An input reads `null` when nothing is connected, `connected` when the Tap does not measure it, `silent` or `active` when it does. A level is given only while the state is `active`.

A further copy of a rack module is `racks/<module>-<number>/...`, with the same parameters.
