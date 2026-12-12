// Problem story in three steps: Geplant · Passiert · Abschluss (S3, R1), with the optional
// details (V6) in step 2 and the refund status (V7) in step 3.

import { useCallback, useMemo, useRef, useState } from "react";
import { Link, useNavigate, useParams } from "react-router";
import { DurationBars } from "../components/DurationBars";
import { ChoiceGroup, TextField, TextareaField, optionsFrom } from "../components/Fields";
import { Notice } from "../components/Notice";
import { LoadingBlock } from "../components/StoryCard";
import { errorText, useT } from "../i18n";
import type { Messages } from "../i18n/de";
import { ApiError, api } from "../lib/api";
import { compute } from "../lib/calc";
import { useCaptcha } from "../lib/captcha";
import { delay as formatDelay, duration, moneyInput, parseMoney } from "../lib/format";
import { useLoad, usePage } from "../lib/hooks";
import { editTokens } from "../lib/storage";
import type { Alternative, CostEffect, Reason, Refund, Story, StoryInput } from "../lib/types";
import { DetailsFields, type DetailsForm, detailsFromStory, detailsInput, emptyDetails } from "./DetailsFields";
import {
  BasicsFields,
  CaptchaLine,
  DraftNotice,
  type Errors,
  Honeypot,
  PrivacyHint,
  checkFields,
  emptyBasics,
  focusFirstError,
  useDraft,
  validateBasics,
  type BasicsForm,
} from "./formShared";

interface ProblemFormState extends BasicsForm {
  planned_departure: string;
  planned_arrival: string;
  reasons: Reason[];
  alternatives: Alternative[];
  actual_arrival: string;
  details: DetailsForm;
  cost_effect: CostEffect | "";
  cost_amount: string;
  refund: Refund | "";
  comment: string;
}

const STEP_FIELDS: (keyof ProblemFormState)[][] = [
  ["origin", "destination", "mode", "date", "line", "planned_departure", "planned_arrival"],
  ["reasons", "alternatives", "actual_arrival", "details"],
  ["cost_effect", "cost_amount", "refund", "comment"],
];
const CHOICE_FIELDS = new Set<keyof ProblemFormState>(["reasons", "alternatives", "cost_effect", "refund"]);
const MAX_COMMENT = 2000;

const empty = (): ProblemFormState => ({
  ...emptyBasics(),
  planned_departure: "",
  planned_arrival: "",
  reasons: [],
  alternatives: [],
  actual_arrival: "",
  details: emptyDetails(),
  cost_effect: "",
  cost_amount: "",
  refund: "",
  comment: "",
});

const isEmpty = (d: { form: ProblemFormState }) =>
  !d.form.origin && !d.form.destination && !d.form.planned_departure && !d.form.reasons.length && !d.form.comment;

const fromStory = (s: Story): ProblemFormState => ({
  origin: s.origin,
  destination: s.destination,
  date: s.date,
  mode: s.mode,
  line: s.line ?? "",
  planned_departure: s.planned_departure ?? "",
  planned_arrival: s.planned_arrival ?? "",
  reasons: s.reasons,
  alternatives: s.alternatives,
  actual_arrival: s.actual_arrival ?? "",
  details: detailsFromStory(s.details),
  cost_effect: s.cost_effect ?? "",
  cost_amount: moneyInput(s.cost_amount_cents),
  refund: s.refund ?? "",
  comment: s.comment,
});

function validateStep(t: Messages, step: number, f: ProblemFormState): Errors<ProblemFormState> {
  const e: Errors<ProblemFormState> = {};
  const m = t.problem.errors;
  if (step === 0) {
    Object.assign(e, validateBasics(t, f));
    if (!f.planned_departure) e.planned_departure = m.departure;
    if (!f.planned_arrival) e.planned_arrival = m.arrival;
    else if (f.planned_arrival === f.planned_departure) e.planned_arrival = m.sameTimes;
  } else if (step === 1) {
    if (!f.reasons.length) e.reasons = m.reasons;
    if (!f.alternatives.length) e.alternatives = m.alternatives;
    if (!f.alternatives.includes("none") && !f.actual_arrival) e.actual_arrival = m.actualArrival;
  } else {
    if ((f.cost_effect === "more" || f.cost_effect === "less") && f.cost_amount.trim()) {
      const cents = parseMoney(f.cost_amount);
      if (cents === null || cents > 999_999) e.cost_amount = m.amount;
    }
    if ([...f.comment].length > MAX_COMMENT) e.comment = t.form.errors.maxChars(MAX_COMMENT);
  }
  return e;
}

function toInput(f: ProblemFormState): StoryInput {
  const costWithAmount = f.cost_effect === "more" || f.cost_effect === "less";
  const didNotTravel = f.alternatives.includes("none");
  return {
    kind: "problem",
    origin: f.origin,
    destination: f.destination,
    date: f.date,
    mode: f.mode,
    line: f.line || null,
    planned_departure: f.planned_departure,
    planned_arrival: f.planned_arrival,
    reasons: f.reasons,
    alternatives: f.alternatives,
    actual_arrival: didNotTravel ? null : f.actual_arrival,
    details: detailsInput(f.details, didNotTravel),
    cost_effect: f.cost_effect || "unknown",
    cost_amount_cents: costWithAmount && f.cost_amount.trim() ? parseMoney(f.cost_amount) : null,
    refund: f.refund || null,
    comment: f.comment,
  };
}

/** Server field name → form field name. */
const serverField = (field: string): keyof ProblemFormState | null => {
  const mapped = field === "cost_amount_cents" ? "cost_amount" : field;
  return STEP_FIELDS.flat().includes(mapped as keyof ProblemFormState) ? (mapped as keyof ProblemFormState) : null;
};

const fieldId = (field: string) => (CHOICE_FIELDS.has(field as keyof ProblemFormState) ? `fs-${field}` : `p-${field}`);

export function ProblemFormPage() {
  const { id } = useParams();
  if (!id) return <ProblemForm />;
  return <EditLoader id={id} />;
}

function EditLoader({ id }: { id: string }) {
  const { t } = useT();
  const token = editTokens.get(id);
  const story = useLoad(() => api.get(id), [id]);
  if (!token) return <NotEditable id={id} />;
  if (story.loading) return <LoadingBlock label={t.form.loadingStory} height={220} />;
  if (story.error || !story.data || story.data.kind !== "problem") return <NotEditable id={id} />;
  return <ProblemForm edit={{ id, token, story: story.data }} />;
}

export function NotEditable({ id }: { id: string }) {
  const { t } = useT();
  const heading = usePage(t.form.notEditable);
  return (
    <>
      <h1 ref={heading} tabIndex={-1}>
        {t.form.notEditable}
      </h1>
      <p>
        {t.form.notEditableText} <Link to="/impressum">{t.layout.imprint}</Link>.
      </p>
      <Link className="btn" to={`/story/${id}`}>
        {t.form.toStory}
      </Link>
    </>
  );
}

function ProblemForm({ edit }: { edit?: { id: string; token: string; story: Story } }) {
  const { t, lang } = useT();
  const navigate = useNavigate();
  const title = edit ? t.problem.editTitle : t.problem.title;
  const heading = usePage(title);
  const [form, setForm] = useState<ProblemFormState>(() => (edit ? fromStory(edit.story) : empty()));
  const [step, setStep] = useState(0);
  const [errors, setErrors] = useState<Errors<ProblemFormState>>({});
  const [stepError, setStepError] = useState<string | null>(null);
  const [submitError, setSubmitError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [honeypot, setHoneypot] = useState("");
  const stepHeading = useRef<HTMLHeadingElement>(null);
  const captcha = useCaptcha(!edit);

  const draftValue = useMemo(() => ({ form, step }), [form, step]);
  const draft = useDraft(
    "problem",
    !edit,
    draftValue,
    useCallback((d: { form: ProblemFormState; step: number }) => {
      const base = empty();
      setForm({ ...base, ...d.form, details: { ...base.details, ...d.form.details } });
      setStep(Math.min(Math.max(d.step, 0), 2));
    }, []),
    isEmpty,
  );

  const set = useCallback(<K extends keyof ProblemFormState>(key: K, value: ProblemFormState[K]) => {
    setForm((f) => ({ ...f, [key]: value }));
    setErrors((e) => (e[key] ? { ...e, [key]: undefined } : e));
    setStepError(null);
  }, []);

  const didNotTravel = form.alternatives.includes("none");
  const durations = compute(form.planned_departure, form.planned_arrival, didNotTravel ? null : form.actual_arrival);

  const goTo = (next: number) => {
    setStep(next);
    setStepError(null);
    requestAnimationFrame(() => {
      stepHeading.current?.focus({ preventScroll: true });
      window.scrollTo({ top: 0 });
    });
  };

  const showErrors = (errs: Errors<ProblemFormState>) => {
    setErrors(errs);
    setStepError(checkFields(t, errs as Record<string, string>));
    if (errs.details) setForm((f) => ({ ...f, details: { ...f.details, open: true } }));
    focusFirstError(STEP_FIELDS.flat() as string[], errs as Record<string, string>, fieldId);
  };

  const next = () => {
    const errs = validateStep(t, step, form);
    if (Object.keys(errs).length) return showErrors(errs);
    setErrors({});
    goTo(step + 1);
  };

  const submit = async () => {
    for (let s = 0; s < 3; s++) {
      const errs = validateStep(t, s, form);
      if (Object.keys(errs).length) {
        if (s !== step) goTo(s);
        return showErrors(errs);
      }
    }
    setSubmitting(true);
    setSubmitError(null);
    setStepError(null);
    const input = toInput(form);
    try {
      if (edit) {
        await api.update(edit.id, input, edit.token);
        navigate(`/story/${edit.id}`, { state: { notice: "updated" } });
        return;
      }
      let created: { story: Story; edit_token: string } | null = null;
      for (let attempt = 0; !created; attempt++) {
        const solution = await captcha.take();
        try {
          created = await api.create(input, solution, honeypot);
        } catch (e) {
          if (e instanceof ApiError && e.code === "captcha_invalid" && attempt < 1) continue;
          throw e;
        }
      }
      editTokens.set(created.story.id, created.edit_token);
      draft.clear();
      navigate(`/story/${created.story.id}`, { state: { notice: "created" } });
    } catch (e) {
      const err = e as ApiError;
      const field = err.field ? serverField(err.field) : null;
      if (field) {
        const target = STEP_FIELDS.findIndex((fields) => fields.includes(field));
        if (target !== step) goTo(target);
        // German: the server's specific message; English: a generic message for the field.
        const message =
          lang === "de" && err.message ? err.message : field === "details" ? t.problem.errors.details : errorText(t, lang, err);
        showErrors({ [field]: message });
      } else {
        setSubmitError(errorText(t, lang, err));
      }
    } finally {
      setSubmitting(false);
    }
  };

  const onSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (submitting) return;
    if (step < 2) next();
    else void submit();
  };

  const submitLabel =
    step < 2
      ? t.problem.next
      : submitting
        ? edit
          ? t.common.saving
          : captcha.status === "working"
            ? t.form.captchaBusy
            : t.form.publishing
        : edit
          ? t.form.saveChanges
          : t.problem.publish;

  return (
    <>
      <Link className="back-link" to={edit ? `/story/${edit.id}` : "/neu"}>
        ← {edit ? t.form.backToStory : t.common.cancel}
      </Link>
      <div className="form-head">
        <h1 ref={heading} tabIndex={-1}>
          {title}
        </h1>
      </div>

      <ol className="steps" aria-label={t.problem.progress}>
        {t.problem.steps.map((label, i) => (
          <li key={label} aria-current={i === step ? "step" : undefined} className={i < step ? "is-done" : undefined}>
            {label}
            {i < step && <span className="sr-only"> ({t.problem.done})</span>}
          </li>
        ))}
      </ol>

      {draft.restored && (
        <DraftNotice
          onDiscard={() => {
            draft.clear();
            setForm(empty());
            setStep(0);
          }}
          onKeep={draft.dismiss}
        />
      )}
      {step === 0 && !edit && <PrivacyHint />}

      <form noValidate onSubmit={onSubmit} className="step" aria-labelledby="step-title">
        <h2 id="step-title" ref={stepHeading} tabIndex={-1}>
          <span className="sr-only">{t.problem.stepOf(step + 1)}</span>
          {t.problem.stepTitles[step]}
        </h2>

        {step === 0 && (
          <>
            <BasicsFields form={form} set={set} errors={errors} prefix="p" modeLabel={t.problem.mode} />
            <p className="field__hint" id="p-times-hint" style={{ marginTop: -4, marginBottom: 8 }}>
              {t.problem.timesHint}
            </p>
            <div className="row2">
              <TextField
                id="p-planned_departure"
                label={t.problem.departure}
                type="time"
                value={form.planned_departure}
                onChange={(e) => set("planned_departure", e.target.value)}
                error={errors.planned_departure}
                aria-describedby={errors.planned_departure ? "p-planned_departure-error p-times-hint" : "p-times-hint"}
              />
              <TextField
                id="p-planned_arrival"
                label={t.problem.arrival}
                type="time"
                value={form.planned_arrival}
                onChange={(e) => set("planned_arrival", e.target.value)}
                error={errors.planned_arrival}
                aria-describedby={errors.planned_arrival ? "p-planned_arrival-error p-times-hint" : "p-times-hint"}
              />
            </div>
          </>
        )}

        {step === 1 && (
          <>
            <ChoiceGroup
              name="reasons"
              legend={t.problem.reasons}
              hint={t.form.multi}
              options={optionsFrom(t.labels.reasons)}
              value={form.reasons}
              onChange={(v) => set("reasons", v)}
              error={errors.reasons}
            />
            <ChoiceGroup
              name="alternatives"
              legend={t.problem.alternatives}
              hint={t.problem.alternativesHint}
              options={optionsFrom(t.labels.alternatives)}
              value={form.alternatives}
              onChange={(v) => set("alternatives", v)}
              exclusive={["none"]}
              error={errors.alternatives}
            />
            {!didNotTravel && (
              <TextField
                id="p-actual_arrival"
                label={t.problem.actualArrival}
                hint={t.problem.actualArrivalHint}
                type="time"
                value={form.actual_arrival}
                onChange={(e) => set("actual_arrival", e.target.value)}
                error={errors.actual_arrival}
              />
            )}
            <DetailsFields
              value={form.details}
              onChange={(v) => set("details", v)}
              basics={form}
              didNotTravel={didNotTravel}
              delay={durations.delay}
              error={errors.details}
            />
          </>
        )}

        {step === 2 && (
          <>
            <ChoiceGroup
              name="cost_effect"
              legend={t.problem.cost}
              hint={t.problem.costHint}
              options={optionsFrom(t.labels.cost)}
              value={form.cost_effect ? [form.cost_effect] : []}
              onChange={(v) => set("cost_effect", v[0] ?? "")}
              multiple={false}
              layout="tiles"
              columns4
              error={errors.cost_effect}
            />
            {(form.cost_effect === "more" || form.cost_effect === "less") && (
              <div className="amount">
                <TextField
                  id="p-cost_amount"
                  label={form.cost_effect === "more" ? t.problem.costMore : t.problem.costLess}
                  optional
                  inputMode="decimal"
                  placeholder={lang === "de" ? "0,00" : "0.00"}
                  autoComplete="off"
                  value={form.cost_amount}
                  onChange={(e) => set("cost_amount", e.target.value)}
                  error={errors.cost_amount}
                />
              </div>
            )}
            <ChoiceGroup<Refund | "">
              name="refund"
              legend={
                <>
                  {t.problem.refund} <span className="field__optional">({t.common.optional})</span>
                </>
              }
              hint={t.problem.refundHint}
              options={[{ value: "", label: t.problem.refundNone }, ...optionsFrom<Refund>(t.labels.refund)]}
              value={[form.refund]}
              onChange={(v) => set("refund", v[0] ?? "")}
              multiple={false}
              layout="tiles"
              error={errors.refund}
            />
            <TextareaField
              id="p-comment"
              label={t.problem.comment}
              optional
              hint={t.form.noPersonal}
              maxChars={MAX_COMMENT}
              rows={5}
              value={form.comment}
              onChange={(e) => set("comment", e.target.value)}
              error={errors.comment}
            />
            <section className="panel" aria-labelledby="summary-title">
              <h3 id="summary-title" style={{ marginBottom: 10 }}>
                {t.problem.summary(form.origin || "?", form.destination || "?")}
              </h3>
              <DurationBars planned={durations.planned} actual={durations.actual} didNotTravel={didNotTravel} large />
              {durations.delay !== null && (
                <p style={{ margin: "10px 0 0" }}>
                  {t.problem.arrivalResult} <strong>{formatDelay(durations.delay)}</strong>
                </p>
              )}
            </section>
            {!edit && <Honeypot value={honeypot} onChange={setHoneypot} />}
          </>
        )}

        {stepError && (
          <p className="field__error" role="alert" style={{ margin: "4px 0 10px" }}>
            {stepError}
          </p>
        )}
        {submitError && (
          <Notice tone="error" live>
            <p>{submitError}</p>
          </Notice>
        )}

        <div className="step-actions">
          {step > 0 && (
            <button type="button" className="btn btn--back" onClick={() => goTo(step - 1)}>
              {t.common.back}
              <span className="sr-only">{t.problem.backToStep(step)}</span>
            </button>
          )}
          <button type="submit" className="btn btn--signal" disabled={submitting} aria-disabled={submitting}>
            {submitLabel}
          </button>
        </div>
        {step === 2 && !edit && <CaptchaLine status={captcha.status} onRetry={captcha.retry} />}
      </form>

      {durations.planned !== null && step < 2 && (
        <div className="summary-bar" aria-hidden="true">
          <div className="summary-bar__times">
            <span>
              {t.problem.planned} {duration(durations.planned)}
            </span>
            <span>
              {durations.actual !== null
                ? `${t.problem.actual} ${duration(durations.actual)}`
                : didNotTravel
                  ? t.problem.notTravelled
                  : `${t.problem.actual} –`}
            </span>
          </div>
          {durations.delay !== null ? (
            <span className={`summary-bar__delay${durations.delay <= 0 ? " summary-bar__delay--neutral" : ""}`}>
              {formatDelay(durations.delay)}
            </span>
          ) : (
            <span className="summary-bar__delay summary-bar__delay--neutral">{form.line || ""}</span>
          )}
        </div>
      )}
    </>
  );
}
