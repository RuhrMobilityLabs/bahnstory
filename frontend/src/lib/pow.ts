// Proof-of-work solver (captcha, ADR-003). Pure function so it can run in a Web Worker,
// on the main thread as fallback, and in tests.

import { sha256Hex } from "./sha256";

export interface PowTask {
  salt: string;
  challenge: string;
  max_number: number;
}

/** Find n in [start, end] with sha256(salt + n) === challenge, or null. */
export function searchRange(task: PowTask, start: number, end: number): number | null {
  for (let n = start; n <= end; n++) {
    if (sha256Hex(task.salt + n) === task.challenge) return n;
  }
  return null;
}
