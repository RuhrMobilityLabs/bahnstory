// Story detail (S5 problem, S6 positive) with edit/delete, refund update and edit link
// export for the author (V7, V10), and flagging for everyone else.

import { Copy, Flag, KeyRound, Link2, Pencil, Trash2 } from "lucide-react";
import { useRef, useState } from "react";
import { Link, useLocation, useNavigate, useParams } from "react-router";
import { DurationBars } from "../components/DurationBars";
import { ChoiceGroup, SelectField, TextareaField, optionsFrom } from "../components/Fields";
import { Journey } from "../components/Journey";
import { Sun } from "../components/Logo";
import { Notice } from "../components/Notice";
import { RouteName } from "../components/RouteName";
import { LoadingBlock, modeLine, reasonClass } from "../components/StoryCard";
import { errorText, useT } from "../i18n";
import { ApiError, api } from "../lib/api";
import { useCaptcha } from "../lib/captcha";
import { delay, delaySpoken, duration, longDate, money, travelDate } from "../lib/format";
import { useLoad, usePage } from "../lib/hooks";
import { editTokens } from "../lib/storage";
import type { CaptchaSolution, FlagReason, Refund, Story } from "../lib/types";

type NoticeKey = "created" | "updated" | "imported";

export function StoryDetail() {
  const { t, lang } = useT();
  const { id = "" } = useParams();
  const story = useLoad(() => api.get(id), [id]);
  const location = useLocation();
  const key = (location.state as { notice?: string } | null)?.notice as NoticeKey | undefined;
  const notice = key && ["created", "updated", "imported"].includes(key) ? t.detail[key] : undefined;
  // Focus the real heading once loaded; with a success notice, focus that instead.
  const heading = usePage(story.data ? `${story.data.origin} → ${story.data.destination}` : "Story", {
    ready: !story.loading,
    focus: !(notice && story.data),
  });

  if (story.loading) {
    return <LoadingBlock label={t.form.loadingStory} height={220} />;
  }
  if (story.error || !story.data) {
    const notFound = (story.error as { status?: number } | null)?.status === 404;
    return (
      <>
        <Link className="back-link" to="/storys">
          ← {t.detail.backToList}
        </Link>
        <h1 ref={heading} tabIndex={-1}>
          {notFound ? t.detail.notFound : t.detail.loadError}
        </h1>
        <p className="muted">{notFound ? t.detail.notFoundText : errorText(t, lang, story.error)}</p>
        {!notFound && (
          <button type="button" className="btn" onClick={story.reload}>
            {t.common.retry}
          </button>
        )}
      </>
    );
  }
  return <Detail story={story.data} headingRef={heading} notice={notice} />;
}

function Detail({
  story: initial,
  headingRef,
  notice,
}: {
  story: Story;
  headingRef: React.RefObject<HTMLHeadingElement | null>;
  notice?: string;
}) {
  const { t } = useT();
  const [story, setStory] = useState(initial);
  const positive = story.kind === "positive";
  return (
    <>
      <Link className="back-link" to="/storys">
        ← {t.detail.backToList}
      </Link>
      {notice && (
        <Notice tone="success" live autoFocus>
          <p>{notice}</p>
        </Notice>
      )}
      {positive ? (
        <PositiveDetail story={story} headingRef={headingRef} />
      ) : (
        <ProblemDetail story={story} headingRef={headingRef} onChange={setStory} />
      )}
      {story.comment && (
        <section className="panel" aria-labelledby="comment-title">
          <h2 id="comment-title">{positive ? t.detail.story : t.detail.comment}</h2>
          <p className="comment-text">{story.comment}</p>
        </section>
      )}
      <p className="caption">
        {t.detail.entered(longDate(story.created_at), !!story.updated_at)} {t.common.selfReported}
      </p>
      <Actions story={story} />
    </>
  );
}

function ProblemDetail({
  story,
  headingRef,
  onChange,
}: {
  story: Story;
  headingRef: React.RefObject<HTMLHeadingElement | null>;
  onChange: (story: Story) => void;
}) {
  const { t } = useT();
  const didNotTravel = story.alternatives.includes("none");
  const d = story.delay_minutes;
  return (
    <>
      <div className="detail-head">
        <div>
          <h1 ref={headingRef} tabIndex={-1}>
            <RouteName origin={story.origin} destination={story.destination} />
          </h1>
          <p className="muted" style={{ margin: "6px 0 0" }}>
            {travelDate(story.date)} · {modeLine(t, story)}
          </p>
        </div>
        {didNotTravel ? (
          <p className="big-figure big-figure--neutral" style={{ margin: 0 }}>
            {t.detail.notTravelled}
          </p>
        ) : (
          d !== null && (
            <p className={`big-figure${d <= 0 ? " big-figure--neutral" : ""}`} style={{ margin: 0 }}>
              <span aria-hidden="true">{delay(d)}</span>
              <span className="sr-only">{delaySpoken(d)}</span>
            </p>
          )
        )}
      </div>

      <section className="panel" aria-labelledby="times-title">
        <h2 id="times-title">{t.detail.times}</h2>
        <DurationBars planned={story.planned_minutes} actual={story.actual_minutes} didNotTravel={didNotTravel} large />
        <dl className="facts" style={{ marginTop: 14 }}>
          <div>
            <dt>{t.detail.plannedDeparture}</dt>
            <dd>{story.planned_departure}</dd>
          </div>
          <div>
            <dt>{t.detail.plannedArrival}</dt>
            <dd>{story.planned_arrival}</dd>
          </div>
          <div>
            <dt>{t.detail.actualArrival}</dt>
            <dd>{story.actual_arrival ?? "–"}</dd>
          </div>
          <div>
            <dt>{t.detail.travelTime}</dt>
            <dd>
              {story.actual_minutes !== null ? duration(story.actual_minutes) : "–"}
              <span className="sr-only">{t.detail.instead(duration(story.planned_minutes ?? 0))}</span>
            </dd>
          </div>
        </dl>
      </section>

      <Journey story={story} />

      <div className="duo">
        <section className="panel" aria-labelledby="what-title">
          <h2 id="what-title">{t.detail.what}</h2>
          <ul className="badges" style={{ marginTop: 0 }}>
            {story.reasons.map((r) => (
              <li key={r} className={`badge ${reasonClass(r)}`}>
                {t.labels.reasons[r]}
              </li>
            ))}
          </ul>
          <h2 style={{ marginTop: 16 }}>{t.detail.how}</h2>
          <ul className="badges" style={{ marginTop: 0 }}>
            {story.alternatives.map((a) => (
              <li key={a} className={`badge ${a === "rail_replacement" ? "badge--sev" : ""}`}>
                {t.labels.alternatives[a]}
              </li>
            ))}
          </ul>
        </section>
        <section className="panel" aria-labelledby="cost-title">
          <h2 id="cost-title">{t.detail.costs}</h2>
          <p style={{ margin: 0, fontSize: 18 }}>{costText(t, story)}</p>
          <RefundBlock story={story} onChange={onChange} />
        </section>
      </div>
    </>
  );
}

function costText(t: ReturnType<typeof useT>["t"], story: Story) {
  const amount = story.cost_amount_cents !== null ? ` (${money(story.cost_amount_cents)})` : "";
  switch (story.cost_effect ?? "unknown") {
    case "more":
      return t.detail.costMore(amount);
    case "less":
      return t.detail.costLess(amount);
    case "same":
      return t.detail.costSame;
    default:
      return t.detail.costUnknown;
  }
}

/** Refund status (V7); the author can update it without a full edit. */
function RefundBlock({ story, onChange }: { story: Story; onChange: (story: Story) => void }) {
  const { t, lang } = useT();
  const token = editTokens.get(story.id);
  const [value, setValue] = useState<Refund | "">(story.refund ?? "");
  const [state, setState] = useState<"idle" | "saving" | "saved">("idle");
  const [error, setError] = useState<string | null>(null);

  const save = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!token) return;
    setState("saving");
    setError(null);
    try {
      const updated = await api.setRefund(story.id, value || null, token);
      onChange(updated);
      setState("saved");
    } catch (err) {
      setError(errorText(t, lang, err));
      setState("idle");
    }
  };

  return (
    <div className="refund">
      <h3 className="refund__title">{t.detail.refund}</h3>
      {!token ? (
        <p style={{ margin: 0 }}>
          {story.refund ? <span className="badge">{t.labels.refund[story.refund]}</span> : <span className="muted">{t.detail.refundNone}</span>}
        </p>
      ) : (
        <form className="refund__form" onSubmit={save} noValidate>
          <SelectField
            id="refund-status"
            label={t.detail.refundChange}
            value={value}
            onChange={(e) => {
              setValue(e.target.value as Refund | "");
              setState("idle");
            }}
            error={error ?? undefined}
          >
            <option value="">{t.detail.refundNone}</option>
            {(Object.keys(t.labels.refund) as Refund[]).map((r) => (
              <option key={r} value={r}>
                {t.labels.refund[r]}
              </option>
            ))}
          </SelectField>
          <button type="submit" className="btn btn--small" disabled={state === "saving" || value === (story.refund ?? "")}>
            {state === "saving" ? t.common.saving : t.common.save}
          </button>
          <p className="small muted" role="status" style={{ margin: 0 }}>
            {state === "saved" ? t.detail.refundSaved : ""}
          </p>
        </form>
      )}
    </div>
  );
}

function PositiveDetail({ story, headingRef }: { story: Story; headingRef: React.RefObject<HTMLHeadingElement | null> }) {
  const { t } = useT();
  return (
    <div className="positive-hero">
      <Sun size={52} />
      <h1 ref={headingRef} tabIndex={-1}>
        <RouteName origin={story.origin} destination={story.destination} />
      </h1>
      <p className="muted" style={{ margin: 0 }}>
        {t.common.positive} · {travelDate(story.date)} · {modeLine(t, story)}
      </p>
      {story.tags.length > 0 && (
        <ul className="badges" aria-label={t.detail.whatWasGood}>
          {story.tags.map((tag) => (
            <li key={tag} className="badge badge--good">
              {t.labels.tags[tag]}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function Actions({ story }: { story: Story }) {
  const { t, lang } = useT();
  const navigate = useNavigate();
  const token = editTokens.get(story.id);
  const [confirming, setConfirming] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState<string>("");
  const confirmRef = useRef<HTMLDivElement>(null);
  const deleteRef = useRef<HTMLButtonElement>(null);

  const remove = async () => {
    if (!token) return;
    setDeleting(true);
    setError(null);
    try {
      await api.remove(story.id, token);
      editTokens.remove(story.id);
      navigate("/", { state: { notice: "deleted" } });
    } catch (e) {
      setError(errorText(t, lang, e));
      setDeleting(false);
    }
  };

  const share = async () => {
    const url = window.location.href.split("#")[0]!;
    try {
      if (navigator.share) {
        await navigator.share({ title: `bahnstory: ${story.origin} → ${story.destination}`, url });
        return;
      }
      await navigator.clipboard.writeText(url);
      setCopied(t.detail.linkCopied);
    } catch {
      setCopied("");
    }
  };

  return (
    <>
      <div className="detail-actions">
        {token && (
          <>
            <Link className="btn" to={`/story/${story.id}/bearbeiten`}>
              <Pencil size={18} aria-hidden="true" /> {t.detail.edit}
            </Link>
            <button
              ref={deleteRef}
              type="button"
              className="btn"
              aria-expanded={confirming}
              onClick={() => {
                setConfirming(true);
                requestAnimationFrame(() => confirmRef.current?.focus());
              }}
            >
              <Trash2 size={18} aria-hidden="true" /> {t.detail.delete}
            </button>
          </>
        )}
        <button type="button" className="btn" onClick={share}>
          <Link2 size={18} aria-hidden="true" /> {t.detail.share}
        </button>
      </div>
      <p className="sr-only" role="status">
        {copied}
      </p>
      {copied && <p className="small muted">{copied}</p>}

      {confirming && token && (
        <div className="confirm" ref={confirmRef} tabIndex={-1} role="group" aria-labelledby="confirm-text">
          <p id="confirm-text">{t.detail.confirmDelete}</p>
          <div className="btn-row">
            <button type="button" className="btn btn--danger" onClick={remove} disabled={deleting}>
              {deleting ? t.detail.deleting : t.detail.confirmYes}
            </button>
            <button
              type="button"
              className="btn"
              onClick={() => {
                setConfirming(false);
                deleteRef.current?.focus();
              }}
            >
              {t.common.cancel}
            </button>
          </div>
          {error && (
            <p className="field__error" role="alert" style={{ marginTop: 8 }}>
              {error}
            </p>
          )}
        </div>
      )}

      {token ? <EditLinkExport id={story.id} token={token} /> : <FlagForm storyId={story.id} />}
    </>
  );
}

/** Edit link export (V10): the token travels in the URL fragment, which is never sent to the server. */
function EditLinkExport({ id, token }: { id: string; token: string }) {
  const { t } = useT();
  const [open, setOpen] = useState(false);
  const [status, setStatus] = useState("");
  const inputRef = useRef<HTMLInputElement>(null);
  const link = `${window.location.origin}/story/${encodeURIComponent(id)}/uebernehmen#k=${encodeURIComponent(token)}`;

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(link);
      setStatus(t.detail.copied);
    } catch {
      inputRef.current?.select();
    }
  };

  return (
    <div style={{ marginTop: 20 }}>
      <button
        type="button"
        className="btn btn--link"
        aria-expanded={open}
        aria-controls="edit-link"
        onClick={() => {
          setOpen((v) => !v);
          setStatus("");
        }}
      >
        <KeyRound size={18} aria-hidden="true" /> {t.detail.exportToggle}
      </button>
      <div id="edit-link" className="panel edit-link" hidden={!open}>
        {open && (
          <>
            <p style={{ marginTop: 0 }}>{t.detail.exportText}</p>
            <Notice tone="error">
              <p>{t.detail.exportWarning}</p>
            </Notice>
            <label className="field__label" htmlFor="edit-link-input">
              {t.detail.exportLabel}
            </label>
            <div className="edit-link__row">
              <input
                ref={inputRef}
                id="edit-link-input"
                className="input"
                type="text"
                readOnly
                value={link}
                onFocus={(e) => e.currentTarget.select()}
              />
              <button type="button" className="btn" onClick={copy}>
                <Copy size={18} aria-hidden="true" /> {t.detail.copy}
              </button>
            </div>
            <p className="small muted" role="status">
              {status}
            </p>
          </>
        )}
      </div>
    </div>
  );
}

function FlagForm({ storyId }: { storyId: string }) {
  const { t, lang } = useT();
  const [open, setOpen] = useState(false);
  const [reason, setReason] = useState<FlagReason | "">("");
  const [note, setNote] = useState("");
  const [state, setState] = useState<"idle" | "sending" | "done">("idle");
  const [error, setError] = useState<string | null>(null);
  const formRef = useRef<HTMLFormElement>(null);
  const openRef = useRef<HTMLButtonElement>(null);
  // Flags need proof of work too; it is computed while the form is open.
  const captcha = useCaptcha(open);

  if (state === "done") {
    return (
      <div style={{ marginTop: 28 }}>
        <Notice tone="success" live autoFocus>
          <p>{t.flag.thanks}</p>
        </Notice>
      </div>
    );
  }

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!reason) {
      setError(t.flag.reasonMissing);
      // After render, so the error is part of the group's description.
      requestAnimationFrame(() => document.querySelector<HTMLInputElement>("#fs-flag-reason input")?.focus());
      return;
    }
    setState("sending");
    setError(null);
    try {
      for (let attempt = 0; ; attempt++) {
        const solution: CaptchaSolution = await captcha.take();
        try {
          await api.flag(storyId, reason, note, solution);
          break;
        } catch (err) {
          if (err instanceof ApiError && err.code === "captcha_invalid" && attempt < 1) continue;
          throw err;
        }
      }
      setState("done");
    } catch (err) {
      setError(errorText(t, lang, err));
      setState("idle");
    }
  };

  return (
    <div style={{ marginTop: 28 }}>
      {!open ? (
        <button
          ref={openRef}
          type="button"
          className="btn btn--link"
          aria-expanded={false}
          onClick={() => {
            setOpen(true);
            requestAnimationFrame(() => formRef.current?.querySelector("input")?.focus());
          }}
        >
          <Flag size={18} aria-hidden="true" /> {t.flag.open}
        </button>
      ) : (
        <form className="panel flag-form" ref={formRef} onSubmit={submit} noValidate aria-labelledby="flag-title">
          <h2 id="flag-title">{t.flag.title}</h2>
          <p className="small muted">{t.flag.intro}</p>
          <ChoiceGroup
            name="flag-reason"
            legend={t.flag.reason}
            options={optionsFrom(t.labels.flags)}
            value={reason ? [reason] : []}
            onChange={(v) => setReason(v[0] ?? "")}
            multiple={false}
            layout="tiles"
            error={error && !reason ? error : undefined}
          />
          <TextareaField
            id="flag-note"
            label={t.flag.note}
            optional
            hint={t.flag.noteHint}
            maxChars={500}
            maxLength={500}
            rows={3}
            value={note}
            onChange={(e) => setNote(e.target.value)}
          />
          {error && reason && (
            <p className="field__error" role="alert">
              {error}
            </p>
          )}
          <div className="btn-row">
            <button type="submit" className="btn btn--primary" disabled={state === "sending"}>
              {state === "sending" ? t.flag.sending : t.flag.send}
            </button>
            <button
              type="button"
              className="btn"
              onClick={() => {
                setOpen(false);
                requestAnimationFrame(() => openRef.current?.focus());
              }}
            >
              {t.common.cancel}
            </button>
          </div>
        </form>
      )}
    </div>
  );
}
