// Background proof-of-work captcha (R6.1, R6.2). A challenge is fetched and solved in a
// Web Worker as soon as a form opens, so publishing is instant for the user.

import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "./api";
import { searchRange } from "./pow";
import type { CaptchaSolution, Challenge } from "./types";

export type CaptchaStatus = "working" | "ready" | "error";

/** Seconds of validity a solution must have left to be used. */
const MIN_REMAINING_SECS = 30;

function solveInWorker(challenge: Challenge, onWorker: (w: Worker | null) => void): Promise<number> {
  if (typeof Worker === "undefined") {
    // Fallback: solve on the main thread (rare, e.g. very old browsers).
    return Promise.resolve(searchRange(challenge, 0, challenge.max_number) ?? -1);
  }
  return new Promise((resolve, reject) => {
    const worker = new Worker(new URL("./pow.worker.ts", import.meta.url), { type: "module" });
    onWorker(worker);
    worker.onmessage = (event: MessageEvent<{ number: number | null }>) => {
      worker.terminate();
      onWorker(null);
      if (event.data.number === null) reject(new Error("no solution"));
      else resolve(event.data.number);
    };
    worker.onerror = (event) => {
      worker.terminate();
      onWorker(null);
      reject(new Error(event.message || "worker failed"));
    };
    worker.postMessage({ salt: challenge.salt, challenge: challenge.challenge, max_number: challenge.max_number });
  });
}

interface Pending {
  promise: Promise<CaptchaSolution>;
  expires: number;
}

export function useCaptcha(enabled = true) {
  const [status, setStatus] = useState<CaptchaStatus>("working");
  const pending = useRef<Pending | null>(null);
  const worker = useRef<Worker | null>(null);
  const alive = useRef(true);

  const start = useCallback((): Pending => {
    setStatus("working");
    const entry: Pending = { promise: Promise.resolve(null as unknown as CaptchaSolution), expires: 0 };
    entry.promise = (async () => {
      const challenge = await api.challenge();
      entry.expires = challenge.expires;
      const number = await solveInWorker(challenge, (w) => (worker.current = w));
      return { salt: challenge.salt, challenge: challenge.challenge, signature: challenge.signature, number };
    })();
    pending.current = entry;
    entry.promise.then(
      () => alive.current && pending.current === entry && setStatus("ready"),
      () => alive.current && pending.current === entry && setStatus("error"),
    );
    return entry;
  }, []);

  useEffect(() => {
    alive.current = true;
    if (enabled) start();
    return () => {
      alive.current = false;
      worker.current?.terminate();
    };
  }, [start, enabled]);

  /** Get a fresh solution (waits if still computing) and prepare the next one. */
  const take = useCallback(async (): Promise<CaptchaSolution> => {
    let entry = pending.current ?? start();
    let solution: CaptchaSolution;
    try {
      solution = await entry.promise;
    } catch {
      entry = start();
      solution = await entry.promise;
    }
    if (entry.expires - Date.now() / 1000 < MIN_REMAINING_SECS) {
      entry = start();
      solution = await entry.promise;
    }
    // Solutions are single-use: start the next one right away.
    start();
    return solution;
  }, [start]);

  const retry = useCallback(() => void start(), [start]);

  return { status, take, retry };
}
