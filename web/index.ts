/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The TRIM rack (DYNAMICS → TRIM): ten M425 Trim Modules, each an insert on any flow (DSP (Digital Signal Processing) audit 2026-12-13, issue
 * #129: "Line up a feed, flip a microphone's polarity, mute a group of channels, in the Tap"). The DSP is this repository's
 * rust/ (wbs-m425), wrapped as the insert "M425" in Ward-Beck-Plugin-Core/inserts and run by the Audio Tap
 * (/api/racks); its output flow is `<source>.Trimmed`.
 *
 * Why ten: a rack is ten modules wide (racks of ten).
 *
 * Used by: src/app.ts (TrimView), src/views/data-stream-view.ts (TRIM_FACES).
 */

import { InsertRack, type InsertFace } from '../../src/modules/insert-rack';
import { trimModuleFace } from './M425';

/** Gives the id of copy `copy` of the M425 (M425, M425.2 …). Why: the rack's ids are the model, then .2, .3 … */
const at = (copy: number) => (copy === 1 ? 'M425' : `M425.${copy}`);
/** All the faces of the TRIM rack, in rack order. */
export const TRIM_FACES: InsertFace[] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((copy) => trimModuleFace(at(copy)));

/** The TRIM view. Why: src/app.ts builds each footer view through one class with `build()`. */
export class TrimView {
  constructor(private element: HTMLElement) {}
  build(): this {
    new InsertRack(this.element, TRIM_FACES, 'TRM').build();
    return this;
  }
}
