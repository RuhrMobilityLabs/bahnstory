// Pieces shared by the problem and the positive form.

import { Loader2, ShieldCheck, ShieldAlert } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { SelectField, TextField } from "../components/Fields";
import { Notice } from "../components/Notice";
import { PlaceInput } from "../components/PlaceInput";
import { useT } from "../i18n";
import type { Messages } from "../i18n/de";
import type { CaptchaStatus } from "../lib/captcha";
import { todayIso } from "../lib/format";
import { drafts } from "../lib/storage";
import type { Mode } from "../lib/types";

export interface BasicsForm {
  origin: string;
  destination: string;
  date: string;
  mode: Mode | "";
  line: string;
}

export type Errors<F> = Partial<Record<keyof F, string>>;

export function validateBasics(t: Messages, f: BasicsForm): Errors<BasicsForm> {
  const e: Errors<BasicsForm> = {};
  if (!f.origin.trim()) e.origin = t.form.errors.origin;
  if (!f.destination.trim()) e.destination = t.form.errors.destination;
  if (!/^\d{4}-\d{2}-\d{2}$/.test(f.date)) e.date = t.form.errors.date;
  else if (f.date > tomorrowIso()) e.date = t.form.errors.dateFuture;
  if (!f.mode) e.mode = t.form.errors.mode;
  return e;
}

/** "Bitte prüf das markierte Feld." / "… die 3 markierten Felder." */
export function checkFields(t: Messages, errors: Record<string, string | undefined>) {
  const count = Object.values(errors).filter(Boolean).length;
  return count === 1 ? t.errors.checkOne : t.errors.checkMany(count);
}

function tomorrowIso() {
  const d = new Date();
  d.setDate(d.getDate() + 1);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

export const emptyBasics = (): BasicsForm => ({ origin: "", destination: "", date: todayIso(), mode: "", line: "" });

interface BasicsProps<F extends BasicsForm> {
  form: F;
  set: <K extends keyof F>(key: K, value: F[K]) => void;
  errors: Errors<F>;
  prefix: string;
  modeLabel: string;
}

export function BasicsFields<F extends BasicsForm>({ form, set, errors, prefix, modeLabel }: BasicsProps<F>) {
  const { t } = useT();
  return (
    <>
      <PlaceInput
        id={`${prefix}-origin`}
        label={t.form.from}
        placeholder={t.form.fromPlaceholder}
        value={form.origin}
        onChange={(v) => set("origin", v as F["origin"])}
        error={errors.origin}
      />
      <PlaceInput
        id={`${prefix}-destination`}
        label={t.form.to}
        placeholder={t.form.toPlaceholder}
        value={form.destination}
        onChange={(v) => set("destination", v as F["destination"])}
        error={errors.destination}
      />
      <SelectField
        id={`${prefix}-mode`}
        label={modeLabel}
        value={form.mode}
        onChange={(e) => set("mode", e.target.value as F["mode"])}
        error={errors.mode}
      >
        <option value="">{t.form.choose}</option>
        {(Object.keys(t.labels.modes) as Mode[]).map((m) => (
          <option key={m} value={m}>
            {t.labels.modes[m]}
          </option>
        ))}
      </SelectField>
      <div className="row2 row2--stack-xs">
        <TextField
          id={`${prefix}-date`}
          label={t.form.date}
          type="date"
          max={todayIso()}
          min="2000-01-01"
          value={form.date}
          onChange={(e) => set("date", e.target.value as F["date"])}
          error={errors.date}
        />
        <TextField
          id={`${prefix}-line`}
          label={t.form.line}
          optional
          placeholder={t.form.linePlaceholder}
          maxLength={20}
          autoCapitalize="characters"
          autoComplete="off"
          value={form.line}
          onChange={(e) => set("line", e.target.value as F["line"])}
          error={errors.line}
        />
      </div>
    </>
  );
}

/** Move focus to the first field with an error. */
export function focusFirstError(order: string[], errors: Record<string, string | undefined>, idFor: (field: string) => string) {
  const first = order.find((f) => errors[f]);
  if (!first) return;
  requestAnimationFrame(() => {
    const el = document.getElementById(idFor(first));
    // For choice groups focus the first option, so the focus ring is visible.
    const target = el instanceof HTMLFieldSetElement ? (el.querySelector<HTMLElement>("input") ?? el) : el;
    target?.focus();
    target?.scrollIntoView({ block: "center", behavior: "smooth" });
  });
}

/** Autosave a draft for new stories and restore it once (R1.9). */
export function useDraft<T>(name: string, enabled: boolean, value: T, restore: (value: T) => void, isEmpty: (value: T) => boolean) {
  const [restored, setRestored] = useState(false);
  const loaded = useRef(false);
  useEffect(() => {
    if (!enabled || loaded.current) return;
    loaded.current = true;
    const draft = drafts.get<T>(name);
    if (draft && !isEmpty(draft.value) && Date.now() - draft.savedAt < 7 * 24 * 3600 * 1000) {
      restore(draft.value);
      setRestored(true);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [enabled, name]);
  useEffect(() => {
    if (!enabled || !loaded.current) return;
    const t = window.setTimeout(() => {
      if (isEmpty(value)) drafts.clear(name);
      else drafts.set(name, value);
    }, 400);
    return () => window.clearTimeout(t);
  }, [enabled, name, value, isEmpty]);
  return {
    restored,
    dismiss: () => setRestored(false),
    clear: () => {
      drafts.clear(name);
      setRestored(false);
    },
  };
}

export function DraftNotice({ onDiscard, onKeep }: { onDiscard: () => void; onKeep: () => void }) {
  const { t } = useT();
  return (
    <Notice tone="info">
      <p>{t.form.draftRestored}</p>
      <div className="btn-row">
        <button type="button" className="btn btn--link" onClick={onDiscard}>
          {t.form.draftDiscard}
        </button>
        <button type="button" className="btn btn--link" onClick={onKeep}>
          {t.form.draftKeep}
        </button>
      </div>
    </Notice>
  );
}

export function PrivacyHint() {
  const { t } = useT();
  return (
    <Notice>
      <p>{t.form.privacy}</p>
    </Notice>
  );
}

export function CaptchaLine({ status, onRetry }: { status: CaptchaStatus; onRetry: () => void }) {
  const { t } = useT();
  return (
    <p className="captcha-status" aria-live="polite">
      {status === "working" && (
        <>
          <Loader2 size={18} aria-hidden="true" className="spin" /> {t.form.captchaWorking}
        </>
      )}
      {status === "ready" && (
        <>
          <ShieldCheck size={18} aria-hidden="true" /> {t.form.captchaReady}
        </>
      )}
      {status === "error" && (
        <>
          <ShieldAlert size={18} aria-hidden="true" /> {t.form.captchaError}{" "}
          <button type="button" className="btn btn--link" onClick={onRetry}>
            {t.common.retry}
          </button>
        </>
      )}
    </p>
  );
}

/** Invisible field that only bots fill in (R6.3). */
export function Honeypot({ value, onChange }: { value: string; onChange: (v: string) => void }) {
  const { t } = useT();
  return (
    <div className="hp" aria-hidden="true">
      <label htmlFor="website">{t.form.honeypot}</label>
      <input id="website" name="website" type="text" tabIndex={-1} autoComplete="off" value={value} onChange={(e) => onChange(e.target.value)} />
    </div>
  );
}
