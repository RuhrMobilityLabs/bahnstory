// Optional details of a problem story (V6, F1.2–F1.9): door-to-door times, planned and
// actual legs, live calculation of door-to-door, ride and waiting time.

import { ChevronDown, Copy, Plus, X } from "lucide-react";
import { useRef, useState } from "react";
import { SelectField, TextField, describedBy } from "../components/Fields";
import { PlaceInput } from "../components/PlaceInput";
import { useT } from "../i18n";
import { detailDurations, sectionTimes, waits } from "../lib/calc";
import { duration } from "../lib/format";
import type { Details, LegMode, LegStatus, Mode, Section } from "../lib/types";

export const MAX_LEGS = 8;
const MAX_LINE = 20;

export interface LegForm {
  mode: LegMode;
  line: string;
  from: string;
  departure: string;
  to: string;
  arrival: string;
  status: LegStatus | "";
}

export interface SectionForm {
  start: string;
  end: string;
  legs: LegForm[];
}

export interface DetailsForm {
  open: boolean;
  planned: SectionForm;
  actual: SectionForm;
}

const emptySection = (): SectionForm => ({ start: "", end: "", legs: [] });
export const emptyDetails = (): DetailsForm => ({ open: false, planned: emptySection(), actual: emptySection() });

const sectionFromStory = (s: Section): SectionForm => ({
  start: s.start ?? "",
  end: s.end ?? "",
  legs: s.legs.map((l) => ({
    mode: l.mode,
    line: l.line ?? "",
    from: l.from ?? "",
    departure: l.departure ?? "",
    to: l.to ?? "",
    arrival: l.arrival ?? "",
    status: l.status ?? "",
  })),
});

export const detailsFromStory = (d: Details | null): DetailsForm =>
  d ? { open: true, planned: sectionFromStory(d.planned), actual: sectionFromStory(d.actual) } : emptyDetails();

const orNull = (v: string) => (v.trim() ? v.trim() : null);

function sectionInput(s: SectionForm, planned: boolean): Section {
  return {
    start: orNull(s.start),
    end: orNull(s.end),
    legs: s.legs.map((l) => ({
      mode: l.mode,
      line: orNull(l.line),
      from: orNull(l.from),
      departure: orNull(l.departure),
      to: orNull(l.to),
      arrival: orNull(l.arrival),
      status: planned && l.status ? l.status : null,
    })),
  };
}

const sectionEmpty = (s: Section) => !s.start && !s.end && s.legs.length === 0;

/** API input for the details, or null when nothing was entered. */
export function detailsInput(d: DetailsForm, didNotTravel: boolean): Details | null {
  if (!d.open) return null;
  const planned = sectionInput(d.planned, true);
  const actual = didNotTravel ? sectionInput(emptySection(), false) : sectionInput(d.actual, false);
  return sectionEmpty(planned) && sectionEmpty(actual) ? null : { planned, actual };
}

const LEG_MODES: LegMode[] = [
  "long_distance",
  "regional",
  "sbahn",
  "subway",
  "tram",
  "bus",
  "rail_replacement",
  "taxi",
  "car",
  "bicycle",
  "e_scooter",
  "walk",
  "other",
];
const STATUSES: LegStatus[] = ["on_time", "delayed", "cancelled", "replaced"];

interface Basics {
  origin: string;
  destination: string;
  mode: Mode | "";
  line: string;
  planned_departure: string;
  planned_arrival: string;
}

interface Props {
  value: DetailsForm;
  onChange: (value: DetailsForm) => void;
  basics: Basics;
  didNotTravel: boolean;
  /** Arrival delay of the main connection, for the door-to-door fallback. */
  delay: number | null;
  error?: string;
}

export function DetailsFields({ value, onChange, basics, didNotTravel, delay, error }: Props) {
  const { t } = useT();
  const set = (patch: Partial<DetailsForm>) => onChange({ ...value, ...patch });
  const setSection = (which: "planned" | "actual", patch: Partial<SectionForm>) =>
    onChange({ ...value, [which]: { ...value[which], ...patch } });

  return (
    <section className="details" id="p-details" tabIndex={-1} aria-describedby={describedBy("p-details", true, error)}>
      <button
        type="button"
        className="details__toggle"
        aria-expanded={value.open}
        aria-controls="details-body"
        onClick={() => set({ open: !value.open })}
      >
        <ChevronDown size={22} aria-hidden="true" className="details__chevron" />
        <span>
          {t.details.toggle} <span className="field__optional">({t.common.optional})</span>
        </span>
      </button>
      <p className="field__hint" id="p-details-hint">
        {t.details.toggleHint}
      </p>
      {error && (
        <p className="field__error" id="p-details-error">
          {error}
        </p>
      )}
      <div id="details-body" hidden={!value.open}>
        {value.open && (
          <>
            <fieldset className="fieldset">
              <legend className="legend">{t.details.door}</legend>
              <p className="field__hint">{t.details.doorHint}</p>
              <div className="row2">
                <TextField
                  id="d-planned-start"
                  label={t.details.startPlanned}
                  type="time"
                  value={value.planned.start}
                  onChange={(e) => setSection("planned", { start: e.target.value })}
                />
                <TextField
                  id="d-planned-end"
                  label={t.details.endPlanned}
                  type="time"
                  value={value.planned.end}
                  onChange={(e) => setSection("planned", { end: e.target.value })}
                />
              </div>
              {!didNotTravel && (
                <div className="row2">
                  <TextField
                    id="d-actual-start"
                    label={t.details.startActual}
                    type="time"
                    value={value.actual.start}
                    onChange={(e) => setSection("actual", { start: e.target.value })}
                  />
                  <TextField
                    id="d-actual-end"
                    label={t.details.endActual}
                    type="time"
                    value={value.actual.end}
                    onChange={(e) => setSection("actual", { end: e.target.value })}
                  />
                </div>
              )}
              <p className="field__hint">{t.details.walkHint}</p>
            </fieldset>

            <LegsEditor
              which="planned"
              legs={value.planned.legs}
              onChange={(legs) => setSection("planned", { legs })}
              first={() => ({
                mode: (basics.mode || "other") as LegMode,
                line: basics.line,
                from: basics.origin,
                departure: basics.planned_departure,
                to: "",
                arrival: "",
                status: "",
              })}
            />

            {!didNotTravel && (
              <LegsEditor
                which="actual"
                legs={value.actual.legs}
                onChange={(legs) => setSection("actual", { legs })}
                first={() => ({
                  mode: (basics.mode || "other") as LegMode,
                  line: "",
                  from: basics.origin,
                  departure: "",
                  to: "",
                  arrival: "",
                  status: "",
                })}
                copy={
                  value.planned.legs.length > 0
                    ? () =>
                        setSection("actual", {
                          legs: value.planned.legs.map((l) => ({ ...l, status: "" })),
                          start: value.actual.start || value.planned.start,
                        })
                    : undefined
                }
              />
            )}

            <Results value={value} didNotTravel={didNotTravel} delay={delay} />
          </>
        )}
      </div>
    </section>
  );
}

function LegsEditor({
  which,
  legs,
  onChange,
  first,
  copy,
}: {
  which: "planned" | "actual";
  legs: LegForm[];
  onChange: (legs: LegForm[]) => void;
  first: () => LegForm;
  copy?: () => void;
}) {
  const { t } = useT();
  const addRef = useRef<HTMLButtonElement>(null);
  const [announce, setAnnounce] = useState("");
  const planned = which === "planned";
  const idFor = (i: number, field: string) => `d-${which}-${i}-${field}`;

  const add = () => {
    const prev = legs[legs.length - 1];
    // Comfort (F1.9): continue where the previous leg ended.
    const leg: LegForm = prev
      ? { mode: prev.mode, line: "", from: prev.to, departure: prev.arrival, to: "", arrival: "", status: "" }
      : first();
    onChange([...legs, leg]);
    const index = legs.length;
    requestAnimationFrame(() => document.getElementById(idFor(index, "mode"))?.focus());
  };

  const remove = (index: number) => {
    onChange(legs.filter((_, i) => i !== index));
    requestAnimationFrame(() => addRef.current?.focus());
  };

  const update = (index: number, patch: Partial<LegForm>) => onChange(legs.map((l, i) => (i === index ? { ...l, ...patch } : l)));

  return (
    <fieldset className="fieldset legs">
      <legend className="legend">{planned ? t.details.planned : t.details.actual}</legend>
      <p className="field__hint">{planned ? t.details.plannedHint : t.details.actualHint}</p>
      {copy && (
        <p>
          <button
            type="button"
            className="btn btn--small"
            onClick={() => {
              copy();
              setAnnounce(t.details.copied);
            }}
          >
            <Copy size={18} aria-hidden="true" /> {t.details.copyPlanned}
          </button>
        </p>
      )}
      <p className="sr-only" role="status">
        {announce}
      </p>
      {legs.length > 0 && (
        <ol className="legs__list">
          {legs.map((leg, i) => (
            <li key={i}>
              <fieldset className="leg">
                <legend className="leg__legend">{t.details.leg(i + 1)}</legend>
                <button type="button" className="leg__remove" onClick={() => remove(i)} aria-label={t.details.removeLeg(i + 1)}>
                  <X size={20} aria-hidden="true" />
                </button>
                <div className="leg__row">
                  <SelectField
                    id={idFor(i, "mode")}
                    label={t.details.mode}
                    value={leg.mode}
                    onChange={(e) => update(i, { mode: e.target.value as LegMode })}
                  >
                    {LEG_MODES.map((m) => (
                      <option key={m} value={m}>
                        {t.labels.legModes[m]}
                      </option>
                    ))}
                  </SelectField>
                  {leg.mode !== "walk" ? (
                    <TextField
                      id={idFor(i, "line")}
                      label={t.details.line}
                      optional
                      maxLength={MAX_LINE}
                      autoComplete="off"
                      autoCapitalize="characters"
                      placeholder={t.form.linePlaceholder}
                      value={leg.line}
                      onChange={(e) => update(i, { line: e.target.value })}
                    />
                  ) : (
                    <span />
                  )}
                </div>
                <div className="leg__row leg__row--time">
                  <PlaceInput id={idFor(i, "from")} label={t.details.from} value={leg.from} onChange={(v) => update(i, { from: v })} />
                  <TextField
                    id={idFor(i, "departure")}
                    label={t.details.departure}
                    type="time"
                    value={leg.departure}
                    onChange={(e) => update(i, { departure: e.target.value })}
                  />
                </div>
                <div className="leg__row leg__row--time">
                  <PlaceInput id={idFor(i, "to")} label={t.details.to} value={leg.to} onChange={(v) => update(i, { to: v })} />
                  <TextField
                    id={idFor(i, "arrival")}
                    label={t.details.arrival}
                    type="time"
                    value={leg.arrival}
                    onChange={(e) => update(i, { arrival: e.target.value })}
                  />
                </div>
                {planned && (
                  <SelectField
                    id={idFor(i, "status")}
                    label={t.details.status}
                    optional
                    value={leg.status}
                    onChange={(e) => update(i, { status: e.target.value as LegStatus | "" })}
                  >
                    <option value="">{t.details.statusNone}</option>
                    {STATUSES.map((s) => (
                      <option key={s} value={s}>
                        {t.labels.legStatus[s]}
                      </option>
                    ))}
                  </SelectField>
                )}
              </fieldset>
            </li>
          ))}
        </ol>
      )}
      {legs.length < MAX_LEGS ? (
        <button ref={addRef} type="button" className="btn btn--small" onClick={add}>
          <Plus size={18} aria-hidden="true" /> {t.details.addLeg}
        </button>
      ) : (
        <p className="field__hint">{t.details.maxLegs(MAX_LEGS)}</p>
      )}
    </fieldset>
  );
}

function Results({ value, didNotTravel, delay }: { value: DetailsForm; didNotTravel: boolean; delay: number | null }) {
  const { t } = useT();
  const d = detailDurations(sectionTimes(value.planned), didNotTravel ? null : sectionTimes(value.actual), delay);
  const rows = [
    { label: t.details.door, planned: d.door_planned, actual: d.door_actual },
    { label: t.stats.ride, planned: d.ride_planned, actual: d.ride_actual },
    { label: t.stats.wait, planned: d.wait_planned, actual: d.wait_actual },
  ].filter((r) => r.planned !== null || r.actual !== null);
  const actualWaits = didNotTravel ? [] : waits(sectionTimes(value.actual));
  if (!rows.length && !actualWaits.length) return null;
  const fmt = (v: number | null) => (v === null ? "–" : duration(v));
  return (
    <section className="panel details__results" aria-labelledby="details-results">
      <h3 id="details-results">{t.details.results}</h3>
      {rows.length > 0 && (
        <table className="mini-table">
          <thead>
            <tr>
              <td />
              <th scope="col">{t.details.resultPlanned}</th>
              {!didNotTravel && <th scope="col">{t.details.resultActual}</th>}
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr key={r.label}>
                <th scope="row">{r.label}</th>
                <td className="num">{fmt(r.planned)}</td>
                {!didNotTravel && <td className="num">{fmt(r.actual)}</td>}
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {value.actual.legs.length > 1 && !didNotTravel && (
        <>
          <h4 className="details__waits-title">{t.details.waitsTitle}</h4>
          {actualWaits.length ? (
            <ul className="waits">
              {actualWaits.map((w, i) => (
                <li key={i}>{t.details.waitAt(w.place, duration(w.minutes))}</li>
              ))}
            </ul>
          ) : (
            <p className="small muted">{t.details.noWaits}</p>
          )}
        </>
      )}
    </section>
  );
}
