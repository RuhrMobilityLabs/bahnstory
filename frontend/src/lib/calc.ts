// Travel time calculations (requirement R4). Mirrors backend/src/calc.rs, which is
// authoritative; this module only powers the live preview in the form.

const DAY = 24 * 60;
export const MAX_EARLY_MINUTES = 120;

/** Parse "HH:MM" (24 h) into minutes after midnight, or null. */
export function parseHHMM(value: string | null | undefined): number | null {
  if (!value || !/^\d{2}:\d{2}$/.test(value)) return null;
  const h = Number(value.slice(0, 2));
  const m = Number(value.slice(3, 5));
  return h < 24 && m < 60 ? h * 60 + m : null;
}

const mod = (n: number, m: number) => ((n % m) + m) % m;

export function plannedMinutes(departure: number, arrival: number): number {
  return mod(arrival - departure, DAY);
}

export function delayMinutes(plannedArrival: number, actualArrival: number): number {
  const diff = mod(actualArrival - plannedArrival, DAY);
  return diff >= DAY - MAX_EARLY_MINUTES ? diff - DAY : diff;
}

export interface Durations {
  planned: number | null;
  actual: number | null;
  delay: number | null;
}

export function compute(departure?: string | null, arrival?: string | null, actualArrival?: string | null): Durations {
  const dep = parseHHMM(departure);
  const arr = parseHHMM(arrival);
  if (dep === null || arr === null || dep === arr) return { planned: null, actual: null, delay: null };
  const planned = plannedMinutes(dep, arr);
  const act = parseHHMM(actualArrival);
  if (act === null) return { planned, actual: null, delay: null };
  const delay = delayMinutes(arr, act);
  return { planned, delay, actual: Math.max(0, planned + delay) };
}

// ---- Optional details (V6, F3). Mirrors calc::detail_durations. ----

export interface LegTimes {
  departure: string | null | undefined;
  arrival: string | null | undefined;
  /** Walking legs do not count as ride time. */
  walk: boolean;
  from?: string | null;
  to?: string | null;
}

export interface SectionTimes {
  start: string | null | undefined;
  end: string | null | undefined;
  legs: LegTimes[];
}

interface SectionLike {
  start: string | null;
  end: string | null;
  legs: { mode: string; departure: string | null; arrival: string | null; from?: string | null; to?: string | null }[];
}

/** Times of a stored section or a form section. */
export const sectionTimes = (s: SectionLike): SectionTimes => ({
  start: s.start,
  end: s.end,
  legs: s.legs.map((l) => ({ departure: l.departure, arrival: l.arrival, walk: l.mode === "walk", from: l.from, to: l.to })),
});

export interface DetailDurations {
  door_planned: number | null;
  door_actual: number | null;
  ride_planned: number | null;
  ride_actual: number | null;
  wait_planned: number | null;
  wait_actual: number | null;
}

export interface Unrolled {
  start: number | null;
  end: number | null;
  legs: { departure: number | null; arrival: number | null; walk: boolean }[];
}

/** Put the times of a section in order: every time is at or after the previous one (an
 * "earlier" time means the next day, F3.7). The first time is placed within ±12 h of
 * `anchor` if given. */
export function unroll(section: SectionTimes, anchor: number | null): Unrolled {
  let prev: number | null = null;
  const place = (value: string | null | undefined): number | null => {
    const t = parseHHMM(value);
    if (t === null) return null;
    const abs: number =
      prev !== null ? prev + mod(t - prev, DAY) : anchor !== null ? anchor + mod(t - anchor + DAY / 2, DAY) - DAY / 2 : t;
    prev = abs;
    return abs;
  };
  const start = place(section.start);
  const legs = section.legs.map((l) => ({ departure: place(l.departure), arrival: place(l.arrival), walk: l.walk }));
  const end = place(section.end);
  return { start, end, legs };
}

export const first = (u: Unrolled) => u.start ?? u.legs[0]?.departure ?? null;
export const last = (u: Unrolled) => u.end ?? u.legs[u.legs.length - 1]?.arrival ?? null;

function ride(u: Unrolled): number | null {
  const rides = u.legs.filter((l) => !l.walk && l.departure !== null && l.arrival !== null).map((l) => l.arrival! - l.departure!);
  return rides.length ? rides.reduce((a, b) => a + b, 0) : null;
}

function gaps(u: Unrolled): (number | null)[] {
  return u.legs.slice(1).map((leg, i) => {
    const before = u.legs[i]!.arrival;
    return leg.departure !== null && before !== null ? leg.departure - before : null;
  });
}

function wait(u: Unrolled): number | null {
  const waits = gaps(u).filter((g): g is number => g !== null);
  return waits.length ? waits.reduce((a, b) => a + b, 0) : null;
}

/** Door-to-door, ride and waiting times. `actual` is null when the traveller did not travel. */
export function detailDurations(planned: SectionTimes, actual: SectionTimes | null, delay: number | null): DetailDurations {
  const p = unroll(planned, null);
  const pFirst = first(p);
  const pLast = last(p);
  const doorPlanned = pFirst !== null && pLast !== null && pLast > pFirst ? pLast - pFirst : null;
  const out: DetailDurations = {
    door_planned: doorPlanned,
    door_actual: null,
    ride_planned: ride(p),
    ride_actual: null,
    wait_planned: wait(p),
    wait_actual: null,
  };
  if (!actual) return out;
  const a = unroll(actual, pFirst);
  const aStart = a.start ?? pFirst;
  const aLast = last(a);
  out.door_actual =
    aStart !== null && aLast !== null
      ? Math.max(0, aLast - aStart)
      : doorPlanned !== null && delay !== null
        ? Math.max(0, doorPlanned + delay)
        : null;
  out.ride_actual = ride(a);
  out.wait_actual = wait(a);
  return out;
}

export interface Wait {
  /** Where the traveller waited (arrival stop of the previous leg, else departure stop of the next). */
  place: string;
  minutes: number;
}

/** The waits between consecutive legs (F1.6 "Wo hast du gewartet?"), longest first is up to the caller. */
export function waits(section: SectionTimes): Wait[] {
  const u = unroll(section, null);
  return gaps(u).flatMap((minutes, i) => {
    if (minutes === null || minutes <= 0) return [];
    const place = section.legs[i]?.to?.trim() || section.legs[i + 1]?.from?.trim() || "";
    return [{ place, minutes }];
  });
}
