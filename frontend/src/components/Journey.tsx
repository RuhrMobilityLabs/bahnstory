// Journey of a story with details (V6): a decorative timeline (planned and actual rows, one
// segment per leg in the colour of its means of transport, waits hatched) and the same
// information as text.

import { useT } from "../i18n";
import { type Unrolled, first, last, sectionTimes, unroll } from "../lib/calc";
import { duration } from "../lib/format";
import type { Leg, LegMode, Section, Story } from "../lib/types";

const MODE_GROUP: Record<LegMode, string> = {
  long_distance: "rail",
  regional: "rail",
  sbahn: "rail",
  subway: "urban",
  tram: "urban",
  bus: "bus",
  rail_replacement: "sev",
  taxi: "road",
  car: "road",
  bicycle: "road",
  e_scooter: "road",
  walk: "walk",
  other: "other",
};

const hhmm = (abs: number) => {
  const m = ((abs % 1440) + 1440) % 1440;
  return `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
};

/** A duration that never breaks inside ("1 h 15 min"). */
const keep = (minutes: number) => duration(minutes).replace(/ /g, "\u00a0");

const isEmpty = (s: Section) => !s.start && !s.end && s.legs.length === 0;

export function Journey({ story }: { story: Story }) {
  const { t } = useT();
  const details = story.details;
  if (!details) return null;
  const didNotTravel = story.alternatives.includes("none");
  const planned = unroll(sectionTimes(details.planned), null);
  const showActual = !didNotTravel && !isEmpty(details.actual);
  const actual = showActual ? unroll(sectionTimes(details.actual), first(planned)) : null;
  if (actual && actual.start === null && actual.legs.length > 0) actual.start = first(planned);

  const times = [planned, actual]
    .filter((u): u is Unrolled => u !== null)
    .flatMap((u) => [u.start, u.end, ...u.legs.flatMap((l) => [l.departure, l.arrival])])
    .filter((v): v is number => v !== null);
  const min = Math.min(...times);
  const max = Math.max(...times);
  const chart = times.length >= 2 && max > min;

  const figures = [
    { label: t.detail.doorToDoor, planned: story.door_planned_minutes, actual: story.door_actual_minutes },
    { label: t.detail.rideTime, planned: story.ride_planned_minutes, actual: story.ride_actual_minutes },
    { label: t.detail.waitTime, planned: story.wait_planned_minutes, actual: story.wait_actual_minutes },
  ].filter((f) => f.planned !== null || f.actual !== null);

  return (
    <section className="panel" aria-labelledby="journey-title">
      <h2 id="journey-title">{t.detail.journey}</h2>
      {figures.length > 0 && (
        <dl className="facts facts--compact">
          {figures.map((f) => (
            <div key={f.label}>
              <dt>{f.label}</dt>
              <dd>
                {f.actual !== null && f.planned !== null && !didNotTravel
                  ? t.detail.plannedVsActual(keep(f.planned), keep(f.actual))
                  : keep(f.planned ?? f.actual!)}
              </dd>
            </div>
          ))}
        </dl>
      )}
      {chart && (
        <div className="timeline" aria-hidden="true">
          <TimelineRow label={t.detail.journeyPlanned} unrolled={planned} legs={details.planned.legs} min={min} max={max} />
          {actual && <TimelineRow label={t.detail.journeyActual} unrolled={actual} legs={details.actual.legs} min={min} max={max} actual />}
          <div className="timeline__axis">
            <span>{hhmm(min)}</span>
            <span>{hhmm(max)}</span>
          </div>
        </div>
      )}
      <div className="duo journey__lists">
        <SectionList title={t.detail.journeyPlanned} section={details.planned} unrolled={planned} />
        {actual && <SectionList title={t.detail.journeyActual} section={details.actual} unrolled={actual} />}
      </div>
    </section>
  );
}

function TimelineRow({
  label,
  unrolled,
  legs,
  min,
  max,
  actual,
}: {
  label: string;
  unrolled: Unrolled;
  legs: Leg[];
  min: number;
  max: number;
  actual?: boolean;
}) {
  const span = max - min;
  const pos = (v: number) => `${((v - min) / span) * 100}%`;
  const width = (a: number, b: number) => `${Math.max(((b - a) / span) * 100, 0.8)}%`;
  const segments: { key: string; from: number; to: number; cls: string }[] = [];
  const firstDep = unrolled.legs[0]?.departure ?? null;
  const lastArr = unrolled.legs[unrolled.legs.length - 1]?.arrival ?? null;
  if (unrolled.start !== null && firstDep !== null && firstDep > unrolled.start)
    segments.push({ key: "access", from: unrolled.start, to: firstDep, cls: "walk" });
  unrolled.legs.forEach((l, i) => {
    if (l.departure !== null && l.arrival !== null && l.arrival >= l.departure) {
      const leg = legs[i]!;
      const broken = leg.status === "cancelled" || leg.status === "replaced";
      segments.push({ key: `leg-${i}`, from: l.departure, to: l.arrival, cls: `${MODE_GROUP[leg.mode]}${broken ? " tl-broken" : ""}` });
    }
    const next = unrolled.legs[i + 1];
    if (next && l.arrival !== null && next.departure !== null && next.departure > l.arrival)
      segments.push({ key: `wait-${i}`, from: l.arrival, to: next.departure, cls: "wait" });
  });
  if (unrolled.end !== null && lastArr !== null && unrolled.end > lastArr)
    segments.push({ key: "egress", from: lastArr, to: unrolled.end, cls: "walk" });
  // Door times only: one neutral bar.
  if (!segments.length) {
    const a = first(unrolled);
    const b = last(unrolled);
    if (a !== null && b !== null && b > a) segments.push({ key: "door", from: a, to: b, cls: "other" });
  }
  return (
    <div className={`timeline__row${actual ? " timeline__row--actual" : ""}`}>
      <span className="timeline__label">{label}</span>
      <div className="timeline__track">
        {segments.map((s) => (
          <span
            key={s.key}
            className={`timeline__seg ${s.cls
              .split(" ")
              .map((c) => (c.startsWith("tl-") ? c : `timeline__seg--${c}`))
              .join(" ")}`}
            style={{ left: pos(s.from), width: width(s.from, s.to) }}
          />
        ))}
      </div>
    </div>
  );
}

function SectionList({ title, section, unrolled }: { title: string; section: Section; unrolled: Unrolled }) {
  const { t } = useT();
  const items: { key: string; text: string; cls?: string }[] = [];
  if (section.start) items.push({ key: "start", text: t.detail.startAt(section.start) });
  section.legs.forEach((leg, i) => {
    const name = leg.mode === "walk" ? t.detail.walkSegment : [t.labels.legModes[leg.mode], leg.line].filter(Boolean).join(" ");
    const from = [leg.from, leg.departure].filter(Boolean).join(" ");
    const to = [leg.to, leg.arrival].filter(Boolean).join(" ");
    const route = from || to ? `: ${from || "?"} → ${to || "?"}` : "";
    const status = leg.status ? ` · ${t.labels.legStatus[leg.status]}` : "";
    items.push({ key: `leg-${i}`, text: `${name}${route}${status}`, cls: `journey__leg journey__leg--${MODE_GROUP[leg.mode]}` });
    const next = unrolled.legs[i + 1];
    const arrival = unrolled.legs[i]?.arrival ?? null;
    if (next && arrival !== null && next.departure !== null && next.departure > arrival) {
      const place = leg.to?.trim() || section.legs[i + 1]?.from?.trim() || "";
      items.push({ key: `wait-${i}`, text: t.details.waitAt(place, duration(next.departure - arrival)), cls: "journey__wait" });
    }
  });
  if (section.end) items.push({ key: "end", text: t.detail.endAt(section.end) });
  if (!items.length) return null;
  return (
    <div>
      <h3 className="journey__title">{title}</h3>
      <ol className="journey">
        {items.map((item) => (
          <li key={item.key} className={item.cls}>
            {item.text}
          </li>
        ))}
      </ol>
    </div>
  );
}
