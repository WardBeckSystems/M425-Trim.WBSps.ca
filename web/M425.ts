/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M425 Trim Module (DSP audit 2026-12-13, issue #129; was TRM-1): gain, MUTE and polarity (Ø) on
 * every channel of a flow, 1 … 64, and on ALL of them; the DSP in this repo's rust/ (wbs-m425), run by the Audio Tap.
 *
 *   ◄ ALL ►   the red screen: which channel the keys below work on (ALL, CH 1 … CH 64)
 *   +0.0 dB   the gain of that channel (ALL included), MUTE when it is muted
 *   GAIN      −60 … +24 dB                MUTE · Ø   latching keys, their lamps lit while the channel is muted / flipped
 *   the output's square VU                IN         the red key: in / out (out: straight through)
 *
 * Every change runs on a 10 ms ramp (no click, Ø turns through zero).
 *
 * Why a separate file: each module face has its own file. Used by: index.ts.
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel and its centre line, mm; the MUTE and Ø columns. Why: one module wide, as the M466. */
const W = 55.49, C = W / 2, L = 15, R = 40.5;

/** The M425 panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'sel', at: [C, 184], w: 52 },
    { kind: 'html', key: 'gain', at: [C, 170], w: 52 },
    { kind: 'knob', key: 'gain_db', label: 'GAIN', at: [C, 140], d: 18, barrel: true, min: -60, max: 24, step: 0.5, unit: 'dB', ticks: 8, scale: [[-60, '-60'], [-40, '-40'], [-20, '-20'], [0, '0'], [24, '+24']] },
    { kind: 'text', at: [C, 119], s: 'GAIN dB' },
    { kind: 'led', label: 'MUTE (the channel is muted)', at: [L, 108], colour: 'red', meter: 'muted' },
    { kind: 'wire', from: [L, 108], to: [L, 99] },
    { kind: 'push', key: 'mute', label: 'MUTE', at: [L, 99], d: 9, colour: 'yellow' },
    { kind: 'text', at: [L, 91.5], s: 'MUTE', size: 2.2 },
    { kind: 'led', label: 'Ø (the channel is flipped)', at: [R, 108], colour: 'amber', meter: 'inverted' },
    { kind: 'wire', from: [R, 108], to: [R, 99] },
    { kind: 'push', key: 'invert', label: 'Ø (polarity)', at: [R, 99], d: 9, colour: 'white' },
    { kind: 'text', at: [R, 91.5], s: 'Ø', size: 2.6 },
    // the output's small square VU, the module's width
    { kind: 'vu', at: [C, 64], w: 46, h: 32, meter: 'vu', square: true },
    { kind: 'led', label: 'IN', at: [C, 46], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [C, 46], to: [C, 34] },
    { kind: 'push', key: 'insert', label: 'IN (lit: trimmed)', at: [C, 34], d: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's EQ / INS)
    keyName('TRIM', [C, 34]),
  ],
};

/** Gives the name of selection `n` on the screen (ALL, CH 1 … CH 64). Why: 0 is ALL in the DSP's `sel`. */
const selName = (n: number) => (n > 0 ? `CH ${n}` : 'ALL');
/** Gives a gain as the screen shows it (+3.5 dB, −12.0 dB). Why: the knob is coarse; the screen is exact. */
const dB = (v: number) => `${v > 0 ? '+' : v < 0 ? '-' : ' '}${Math.abs(v).toFixed(1)} dB`;
/** Draws one ◄ or ► key that moves the selection by `by`. Why: 65 places are too many for a knob; the keys step. */
const step = (id: string, by: number) =>
  `<button type="button" class="trm-step" data-ir-mod="${id}" data-ir-key="sel" data-ir-kind="step" data-ir-step="${by}" data-ir-min="0" data-ir-max="64" title="${by > 0 ? 'next channel' : 'previous channel'}" aria-label="${by > 0 ? 'next channel' : 'previous channel'}">${by > 0 ? '►' : '◄'}</button>`;

/** Makes an M425 face with id `id`. Why: index.ts puts ten in the rack. */
export function m425(id: string): InsertFace {
  return {
    id, label: 'TRIM', groups: [], panel: PANEL,
    // The VU off the output (0 VU = −20 dBFS, as the M466S's).
    meters: (live) => (live ? { ...live.meters, vu: Math.max(-120, ...(live.out_dbfs ?? [])) + 20 } : {}),
    html: (s: Record<string, Setting>) => {
      const sel = Math.round(+(s.sel ?? 0));
      const all = sel === 0;
      // The whole gain of a channel: ALL's added (the DSP's target()); MUTE when it or ALL is muted.
      const whole = +(s.gain_db ?? 0) + (all ? 0 : +(s.all_gain_db ?? 0));
      const muted = !!s.mute || (!all && !!s.all_mute);
      return {
        sel: `<div class="trm-sel">${step(id, -1)}${dotName(selName(sel), 5, 'trm-dm')}${step(id, 1)}</div>`,
        gain: dotName(muted ? 'MUTE' : dB(whole), 8, 'trm-dm'),
      };
    },
  };
}
