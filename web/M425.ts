/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M425 Trim Module (DSP (Digital Signal Processing) audit 2026-12-13, issue #129; was TRM-1): gain, MUTE and polarity (Ø) on
 * every channel of a flow, 1 … 64, and on ALL of them; the DSP in this repository's rust/ (wbs-m425), run by the Audio Tap.
 *
 *   ◄ ALL ►   the red screen: which channel the keys below work on (`ALL`, `CH 1` … `CH 64`)
 *   `+0.0 dB` the gain of that channel (ALL included), MUTE when it is muted
 *   L · R     FINE ten-turn trimmer pots, ±1 decibel in steps of 0.01, on top of GAIN: the left and right channel of the
 *             selected pair (or of ALL). The gain screen shows the value while one turns (`L +0.25`); double-click: centre
 *   GAIN      −60 … +24 decibels          MUTE · Ø   latching keys, their lamps lit while the channel is muted / flipped
 *   the output's square VU (Volume Unit)  IN         the red key: in / out (out: straight through)
 *
 * Every change runs on a 10 millisecond ramp (no click, Ø turns through zero).
 *
 * Why a separate file: each module face has its own file. Used by: index.ts.
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel and its centre line, millimetres; the MUTE and Ø columns. Why: one module wide, as the M466. */
const PANEL_WIDTH = 55.49, CENTRE = PANEL_WIDTH / 2, MUTE_COLUMN = 15, POLARITY_COLUMN = 40.5;
/** The columns of the FINE L and FINE R trimmers, outside the GAIN scale. */
const TRIMMER_LEFT = 7, TRIMMER_RIGHT = PANEL_WIDTH - 7;

/** The turns of the FINE trimmers from end to end. */
const TRIMMER_TURNS = 10;
/** Gives the value of a FINE trimmer: its sign and two decimals, one for each step. */
const trimText = (decibels: number) => `${decibels > 0 ? '+' : decibels < 0 ? '-' : ' '}${Math.abs(decibels).toFixed(2)}`;
/** The settings of the FINE trimmers and the letter that the screen shows before each value. */
const TRIMMER_LETTERS: Record<string, string> = { fine_left_db: 'L', fine_right_db: 'R' };

/** The M425 panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  width: PANEL_WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'sel', at: [CENTRE, 184], width: 52 },
    { kind: 'html', key: 'gain', at: [CENTRE, 170], width: 52 },
    { kind: 'knob', key: 'gain_db', label: 'GAIN', at: [CENTRE, 140], diameter: 18, barrel: true, minimum: -60, maximum: 24, step: 0.5, unit: 'dB', ticks: 8, scale: [[-60, '-60'], [-40, '-40'], [-20, '-20'], [0, '0'], [24, '+24']] },
    { kind: 'text', at: [CENTRE, 119], text: 'GAIN dB' },
    { kind: 'knob', key: 'fine_left_db', label: 'FINE L', at: [TRIMMER_LEFT, 122], diameter: 8, minimum: -1, maximum: 1, step: 0.01, unit: 'dB', scale: [], fmt: trimText, trimmer: { turns: TRIMMER_TURNS, screen: 'gain' } },
    { kind: 'text', at: [TRIMMER_LEFT, 115], text: 'L', size: 2.6 },
    { kind: 'knob', key: 'fine_right_db', label: 'FINE R', at: [TRIMMER_RIGHT, 122], diameter: 8, minimum: -1, maximum: 1, step: 0.01, unit: 'dB', scale: [], fmt: trimText, trimmer: { turns: TRIMMER_TURNS, screen: 'gain' } },
    { kind: 'text', at: [TRIMMER_RIGHT, 115], text: 'R', size: 2.6 },
    { kind: 'led', label: 'MUTE (the channel is muted)', at: [MUTE_COLUMN, 108], colour: 'red', meter: 'muted' },
    { kind: 'wire', from: [MUTE_COLUMN, 108], to: [MUTE_COLUMN, 99] },
    { kind: 'push', key: 'mute', label: 'MUTE', at: [MUTE_COLUMN, 99], diameter: 9, colour: 'yellow' },
    { kind: 'text', at: [MUTE_COLUMN, 91.5], text: 'MUTE', size: 2.2 },
    { kind: 'led', label: 'Ø (the channel is flipped)', at: [POLARITY_COLUMN, 108], colour: 'amber', meter: 'inverted' },
    { kind: 'wire', from: [POLARITY_COLUMN, 108], to: [POLARITY_COLUMN, 99] },
    { kind: 'push', key: 'invert', label: 'Ø (polarity)', at: [POLARITY_COLUMN, 99], diameter: 9, colour: 'white' },
    { kind: 'text', at: [POLARITY_COLUMN, 91.5], text: 'Ø', size: 2.6 },
    // the output's small square VU, the module's width
    { kind: 'vu', at: [CENTRE, 64], width: 46, height: 32, meter: 'vu', square: true },
    // the IN lamp to the right of its key (user, 2026-12-25)
    { kind: 'led', label: 'IN', at: [CENTRE + 11, 34], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [CENTRE + 11, 34], to: [CENTRE, 34] },
    { kind: 'push', key: 'insert', label: 'IN (lit: trimmed)', at: [CENTRE, 34], diameter: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's `EQ` / `INS`)
    keyName('TRIM', [CENTRE, 34]),
  ],
};

/** Gives the name of selection `selection` on the screen (`ALL`, `CH 1` … `CH 64`). Why: 0 is ALL in the DSP's `sel`. */
const selectionName = (selection: number) => (selection > 0 ? `CH ${selection}` : 'ALL');
/** Gives a gain as the screen shows it: its sign, one decimal and the unit. Why: the knob is coarse; the screen is exact. */
const decibelText = (decibels: number) => `${decibels > 0 ? '+' : decibels < 0 ? '-' : ' '}${Math.abs(decibels).toFixed(1)} dB`;
/** Draws one ◄ or ► key that moves the selection by `by`. Why: 65 places are too many for a knob; the keys step. */
const step = (id: string, by: number) =>
  `<button type="button" class="trm-step" data-ir-mod="${id}" data-ir-key="sel" data-ir-kind="step" data-ir-step="${by}" data-ir-min="0" data-ir-max="64" title="${by > 0 ? 'next channel' : 'previous channel'}" aria-label="${by > 0 ? 'next channel' : 'previous channel'}">${by > 0 ? '►' : '◄'}</button>`;

/** Makes an M425 face with id `id`. Why: index.ts puts ten in the rack. */
export function trimModuleFace(id: string): InsertFace {
  return {
    id, label: 'TRIM', groups: [], panel: PANEL,
    // The FINE trimmers rest in the middle, also before a Tap sends them.
    initial: { fine_left_db: 0, fine_right_db: 0 },
    // The VU off the output (0 VU = −20 decibels full scale, as the M466S's).
    meters: (live) => (live ? { ...live.meters, vu: Math.max(-120, ...(live.out_dbfs ?? [])) + 20 } : {}),
    html: (settings: Record<string, Setting>, adjusting?: string) => {
      const selection = Math.round(+(settings.sel ?? 0));
      const all = selection === 0;
      // The whole gain of a channel: ALL's added (the DSP's target()); MUTE when it or ALL is muted.
      const whole = +(settings.gain_db ?? 0) + (all ? 0 : +(settings.all_gain_db ?? 0));
      const muted = !!settings.mute || (!all && !!settings.all_mute);
      // While a FINE trimmer turns, the gain screen shows that trimmer.
      const letter = adjusting ? TRIMMER_LETTERS[adjusting] : undefined;
      const reading = letter ? `${letter} ${trimText(+(settings[adjusting!] ?? 0))}` : muted ? 'MUTE' : decibelText(whole);
      return {
        sel: `<div class="trm-sel">${step(id, -1)}${dotName(selectionName(selection), 5, 'trm-dm')}${step(id, 1)}</div>`,
        gain: dotName(reading, 8, 'trm-dm'),
      };
    },
  };
}
