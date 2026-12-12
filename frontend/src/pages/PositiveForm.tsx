// Positive story ("Lichtblick") on one page (S4, R2).

import { LoadingBlock } from "../components/StoryCard";
import { useCallback, useState } from "react";
import { Link, useNavigate, useParams } from "react-router";
import { ChoiceGroup, TextareaField, optionsFrom } from "../components/Fields";
import { Sun } from "../components/Logo";
import { Notice } from "../components/Notice";
import { errorText, useT } from "../i18n";
import type { Messages } from "../i18n/de";
import { ApiError, api } from "../lib/api";
import { useCaptcha } from "../lib/captcha";
import { useLoad, usePage } from "../lib/hooks";
import { editTokens } from "../lib/storage";
import type { Story, StoryInput, Tag } from "../lib/types";
import { NotEditable } from "./ProblemForm";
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

interface PositiveFormState extends BasicsForm {
  tags: Tag[];
  comment: string;
}

const MAX_TEXT = 2000;
const FIELDS: (keyof PositiveFormState)[] = ["origin", "destination", "mode", "date", "line", "tags", "comment"];
const fieldId = (f: string) => (f === "tags" ? "fs-tags" : `g-${f}`);
const empty = (): PositiveFormState => ({ ...emptyBasics(), tags: [], comment: "" });
const isEmpty = (f: PositiveFormState) => !f.origin && !f.destination && !f.tags.length && !f.comment;

function validate(t: Messages, f: PositiveFormState): Errors<PositiveFormState> {
  const e: Errors<PositiveFormState> = validateBasics(t, f);
  if (!f.tags.length && !f.comment.trim()) e.tags = t.positive.errors.tags;
  if ([...f.comment].length > MAX_TEXT) e.comment = t.form.errors.maxChars(MAX_TEXT);
  return e;
}

export function PositiveFormPage() {
  const { id } = useParams();
  if (!id) return <PositiveForm />;
  return <EditLoader id={id} />;
}

function EditLoader({ id }: { id: string }) {
  const { t } = useT();
  const token = editTokens.get(id);
  const story = useLoad(() => api.get(id), [id]);
  if (!token) return <NotEditable id={id} />;
  if (story.loading) return <LoadingBlock label={t.form.loadingStory} height={220} />;
  if (story.error || !story.data || story.data.kind !== "positive") return <NotEditable id={id} />;
  return <PositiveForm edit={{ id, token, story: story.data }} />;
}

function PositiveForm({ edit }: { edit?: { id: string; token: string; story: Story } }) {
  const { t, lang } = useT();
  const navigate = useNavigate();
  const title = edit ? t.positive.editTitle : t.positive.title;
  const heading = usePage(title);
  const [form, setForm] = useState<PositiveFormState>(() =>
    edit
      ? {
          origin: edit.story.origin,
          destination: edit.story.destination,
          date: edit.story.date,
          mode: edit.story.mode,
          line: edit.story.line ?? "",
          tags: edit.story.tags,
          comment: edit.story.comment,
        }
      : empty(),
  );
  const [errors, setErrors] = useState<Errors<PositiveFormState>>({});
  const [formError, setFormError] = useState<string | null>(null);
  const [submitError, setSubmitError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [honeypot, setHoneypot] = useState("");
  const captcha = useCaptcha(!edit);
  const draft = useDraft("positive", !edit, form, useCallback((v: PositiveFormState) => setForm({ ...empty(), ...v }), []), isEmpty);

  const set = useCallback(<K extends keyof PositiveFormState>(key: K, value: PositiveFormState[K]) => {
    setForm((f) => ({ ...f, [key]: value }));
    setErrors((e) => (e[key] ? { ...e, [key]: undefined } : e));
    setFormError(null);
  }, []);

  const showErrors = (errs: Errors<PositiveFormState>) => {
    setErrors(errs);
    setFormError(checkFields(t, errs as Record<string, string>));
    focusFirstError(FIELDS as string[], errs as Record<string, string>, fieldId);
  };

  const onSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (submitting) return;
    const errs = validate(t, form);
    if (Object.keys(errs).length) return showErrors(errs);
    setErrors({});
    setFormError(null);
    setSubmitError(null);
    setSubmitting(true);
    const input: StoryInput = { kind: "positive", ...form, line: form.line || null };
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
        } catch (err) {
          if (err instanceof ApiError && err.code === "captcha_invalid" && attempt < 1) continue;
          throw err;
        }
      }
      editTokens.set(created.story.id, created.edit_token);
      draft.clear();
      navigate(`/story/${created.story.id}`, { state: { notice: "created" } });
    } catch (err) {
      const apiErr = err as ApiError;
      if (apiErr.field && FIELDS.includes(apiErr.field as keyof PositiveFormState)) {
        showErrors({ [apiErr.field]: lang === "de" && apiErr.message ? apiErr.message : errorText(t, lang, apiErr) });
      } else {
        setSubmitError(errorText(t, lang, apiErr));
      }
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <>
      <Link className="back-link" to={edit ? `/story/${edit.id}` : "/neu"}>
        ← {edit ? t.form.backToStory : t.common.cancel}
      </Link>
      <div className="form-head" style={{ display: "flex", alignItems: "center", gap: 12 }}>
        <Sun size={44} />
        <h1 ref={heading} tabIndex={-1}>
          {title}
        </h1>
      </div>
      {draft.restored && <DraftNotice onDiscard={() => { draft.clear(); setForm(empty()); }} onKeep={draft.dismiss} />}
      {!edit && <PrivacyHint />}

      <form noValidate onSubmit={onSubmit}>
        <BasicsFields form={form} set={set} errors={errors} prefix="g" modeLabel={t.positive.mode} />
        <ChoiceGroup
          name="tags"
          legend={t.positive.tags}
          hint={t.form.multi}
          options={optionsFrom(t.labels.tags)}
          value={form.tags}
          onChange={(v) => set("tags", v)}
          variant="good"
          error={errors.tags}
        />
        <TextareaField
          id="g-comment"
          label={t.positive.story}
          optional
          hint={t.form.noPersonal}
          maxChars={MAX_TEXT}
          rows={5}
          value={form.comment}
          onChange={(e) => set("comment", e.target.value)}
          error={errors.comment}
        />
        {!edit && <Honeypot value={honeypot} onChange={setHoneypot} />}
        {formError && (
          <p className="field__error" role="alert" style={{ margin: "4px 0 10px" }}>
            {formError}
          </p>
        )}
        {submitError && (
          <Notice tone="error" live>
            <p>{submitError}</p>
          </Notice>
        )}
        <button type="submit" className="btn btn--good btn--block" disabled={submitting}>
          {submitting
            ? edit
              ? t.common.saving
              : captcha.status === "working"
                ? t.form.captchaBusy
                : t.form.publishing
            : edit
              ? t.form.saveChanges
              : t.positive.publish}
        </button>
        {!edit && <CaptchaLine status={captcha.status} onRetry={captcha.retry} />}
      </form>
    </>
  );
}
