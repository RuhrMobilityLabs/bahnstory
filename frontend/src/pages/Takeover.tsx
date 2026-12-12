// /story/:id/uebernehmen#k=<token> – accept an exported edit link (V10). The token is in
// the URL fragment, so it never reaches the server logs; it is checked via the API,
// stored on this device and removed from the address bar.

import { useEffect, useRef, useState } from "react";
import { Link, useNavigate, useParams } from "react-router";
import { LoadingBlock } from "../components/StoryCard";
import { errorText, useT } from "../i18n";
import { ApiError, api } from "../lib/api";
import { usePage } from "../lib/hooks";
import { editTokens } from "../lib/storage";

const TOKEN = /^[A-Za-z0-9_-]{20,200}$/;

function tokenFromHash(hash: string): string | null {
  const value = new URLSearchParams(hash.replace(/^#/, "")).get("k");
  return value && TOKEN.test(value) ? value : null;
}

export function Takeover() {
  const { t, lang } = useT();
  const { id = "" } = useParams();
  const navigate = useNavigate();
  const [token] = useState(() => tokenFromHash(window.location.hash));
  const [problem, setProblem] = useState<string | null>(token ? null : t.takeover.incomplete);
  const heading = usePage(t.takeover.title, { ready: problem !== null });
  const started = useRef(false);

  useEffect(() => {
    if (started.current) return;
    started.current = true;
    // Remove the secret from the address bar (and from the history entry) right away.
    window.history.replaceState(window.history.state, "", window.location.pathname);
    if (!token) return;
    api.checkToken(id, token).then(
      () => {
        editTokens.set(id, token);
        navigate(`/story/${id}`, { replace: true, state: { notice: "imported" } });
      },
      (e: unknown) => {
        const status = e instanceof ApiError ? e.status : 0;
        setProblem(status === 403 || status === 404 ? t.takeover.invalid : errorText(t, lang, e));
      },
    );
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  if (!problem) return <LoadingBlock label={t.takeover.checking} height={160} />;
  return (
    <>
      <h1 ref={heading} tabIndex={-1}>
        {t.takeover.title}
      </h1>
      <p>{problem}</p>
      <Link className="btn" to={`/story/${id}`}>
        {t.form.toStory}
      </Link>
    </>
  );
}
