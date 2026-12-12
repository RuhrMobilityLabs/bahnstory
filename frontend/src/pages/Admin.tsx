// /admin – moderation (V9). Loaded as a separate chunk, not linked, noindex. The token is
// kept in sessionStorage only, so it is gone when the tab is closed.

import { LogOut } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { Link } from "react-router";
import { TextField } from "../components/Fields";
import { Notice } from "../components/Notice";
import { RouteName } from "../components/RouteName";
import { LoadingBlock, modeLine } from "../components/StoryCard";
import { errorText, useT } from "../i18n";
import { ApiError, api } from "../lib/api";
import { delay, longDate, travelDate } from "../lib/format";
import { usePage } from "../lib/hooks";
import type { ModerationItem } from "../lib/types";

const KEY = "bahnstory.admin";

const session = {
  get: () => {
    try {
      return sessionStorage.getItem(KEY);
    } catch {
      return null;
    }
  },
  set: (token: string | null) => {
    try {
      if (token) sessionStorage.setItem(KEY, token);
      else sessionStorage.removeItem(KEY);
    } catch {
      // the token then only lives in memory
    }
  },
};

function useNoIndex() {
  useEffect(() => {
    const meta = document.createElement("meta");
    meta.name = "robots";
    meta.content = "noindex, nofollow";
    document.head.appendChild(meta);
    return () => meta.remove();
  }, []);
}

export default function Admin() {
  const { t } = useT();
  useNoIndex();
  const heading = usePage(t.admin.title);
  const [token, setToken] = useState<string | null>(() => session.get());

  const logout = () => {
    session.set(null);
    setToken(null);
  };

  return (
    <>
      <div className="admin-head">
        <h1 ref={heading} tabIndex={-1}>
          {t.admin.title}
        </h1>
        {token && (
          <button type="button" className="btn btn--link" onClick={logout}>
            <LogOut size={18} aria-hidden="true" /> {t.admin.logout}
          </button>
        )}
      </div>
      {token ? (
        <Moderation token={token} onUnauthorized={logout} />
      ) : (
        <Login
          onLogin={(value) => {
            session.set(value);
            setToken(value);
          }}
        />
      )}
    </>
  );
}

function Login({ onLogin }: { onLogin: (token: string) => void }) {
  const { t, lang } = useT();
  const [value, setValue] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    const token = value.trim();
    if (!token) return setError(t.admin.wrongToken);
    setBusy(true);
    setError(null);
    try {
      await api.admin.list(token, "flagged");
      onLogin(token);
    } catch (err) {
      const status = err instanceof ApiError ? err.status : 0;
      setError(status === 401 ? t.admin.wrongToken : status === 404 ? t.admin.disabled : errorText(t, lang, err));
      setBusy(false);
    }
  };

  return (
    <form className="panel" onSubmit={submit} noValidate style={{ maxWidth: 480 }}>
      <TextField
        id="admin-token"
        label={t.admin.token}
        hint={t.admin.tokenHint}
        type="password"
        autoComplete="current-password"
        value={value}
        onChange={(e) => setValue(e.target.value)}
        error={error ?? undefined}
      />
      <button type="submit" className="btn btn--primary" disabled={busy}>
        {busy ? t.common.loading : t.admin.login}
      </button>
    </form>
  );
}

function Moderation({ token, onUnauthorized }: { token: string; onUnauthorized: () => void }) {
  const { t, lang } = useT();
  const [tab, setTab] = useState<"flagged" | "hidden">("flagged");
  const [items, setItems] = useState<ModerationItem[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [status, setStatus] = useState("");

  const load = useCallback(() => {
    setItems(null);
    setError(null);
    api.admin.list(token, tab).then(setItems, (err) => {
      if (err instanceof ApiError && err.status === 401) return onUnauthorized();
      setError(errorText(t, lang, err));
    });
  }, [token, tab, onUnauthorized, t, lang]);

  useEffect(load, [load]);

  const act = async (item: ModerationItem, action: "hide" | "unhide" | "remove") => {
    setError(null);
    try {
      await api.admin[action](token, item.story.id);
      setStatus(`${item.story.origin} → ${item.story.destination}: ${t.admin[action]} ✓`);
      setItems((list) => list?.filter((i) => i.story.id !== item.story.id) ?? null);
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) return onUnauthorized();
      setError(errorText(t, lang, err));
    }
  };

  return (
    <>
      <div className="filters" role="group" aria-label={t.admin.title}>
        {(["flagged", "hidden"] as const).map((value) => (
          <button key={value} type="button" aria-pressed={tab === value} onClick={() => setTab(value)}>
            {t.admin.tabs[value]}
          </button>
        ))}
      </div>
      {tab === "hidden" && <p className="small muted">{t.admin.hiddenNote}</p>}
      <p className="sr-only" role="status">
        {status}
      </p>
      {error && (
        <Notice tone="error" live>
          <p>{error}</p>
        </Notice>
      )}
      {!items && !error && <LoadingBlock label={t.common.loading} height={160} />}
      {items && items.length === 0 && (
        <div className="empty">
          <p>{t.admin.empty}</p>
        </div>
      )}
      {items && items.length > 0 && (
        <ul className="admin-list">
          {items.map((item) => (
            <AdminItem key={item.story.id} item={item} onAction={(a) => act(item, a)} />
          ))}
        </ul>
      )}
    </>
  );
}

function AdminItem({ item, onAction }: { item: ModerationItem; onAction: (action: "hide" | "unhide" | "remove") => void }) {
  const { t } = useT();
  const [confirming, setConfirming] = useState(false);
  const s = item.story;
  const titleId = `admin-${s.id}`;
  return (
    <li className="panel admin-item">
      <article aria-labelledby={titleId}>
        <h2 id={titleId} className="admin-item__title">
          {item.hidden ? (
            <RouteName origin={s.origin} destination={s.destination} />
          ) : (
            <Link to={`/story/${s.id}`}>
              <RouteName origin={s.origin} destination={s.destination} />
            </Link>
          )}
        </h2>
        <p className="small muted" style={{ margin: "4px 0 8px" }}>
          {s.kind === "positive" ? t.common.positive : t.common.problem} · {travelDate(s.date)} · {modeLine(t, s)}
          {s.delay_minutes !== null && <> · {delay(s.delay_minutes)}</>}
          {item.hidden && (
            <>
              {" "}
              · <strong>{t.admin.hiddenBadge}</strong>
            </>
          )}
        </p>
        {s.comment && <p className="comment-text admin-item__comment">{s.comment}</p>}
        {item.flags.length > 0 && (
          <>
            <h3 className="admin-item__flags-title">{t.admin.flags(item.flag_count)}</h3>
            <ul className="admin-item__flags">
              {item.flags.map((f, i) => (
                <li key={i}>
                  <strong>{t.labels.flags[f.reason] ?? f.reason}</strong> – {f.note || <span className="muted">{t.admin.noNote}</span>}{" "}
                  <span className="muted small">({longDate(f.created_at)})</span>
                </li>
              ))}
            </ul>
          </>
        )}
        <div className="btn-row">
          {item.hidden ? (
            <button type="button" className="btn btn--small" onClick={() => onAction("unhide")}>
              {t.admin.unhide}
            </button>
          ) : (
            <button type="button" className="btn btn--small" onClick={() => onAction("hide")}>
              {t.admin.hide}
            </button>
          )}
          {!confirming ? (
            <button type="button" className="btn btn--small" onClick={() => setConfirming(true)}>
              {t.admin.remove}
            </button>
          ) : (
            <span role="group" aria-label={t.admin.confirmRemove} className="btn-row">
              <span>{t.admin.confirmRemove}</span>
              <button type="button" className="btn btn--small btn--danger" onClick={() => onAction("remove")}>
                {t.detail.confirmYes}
              </button>
              <button type="button" className="btn btn--small" onClick={() => setConfirming(false)}>
                {t.common.cancel}
              </button>
            </span>
          )}
        </div>
      </article>
    </li>
  );
}
