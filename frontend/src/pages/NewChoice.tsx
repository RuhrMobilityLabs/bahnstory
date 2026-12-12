import { Clock } from "lucide-react";
import { Link } from "react-router";
import { Sun } from "../components/Logo";
import { useT } from "../i18n";
import { usePage } from "../lib/hooks";

export function NewChoice() {
  const { t } = useT();
  const heading = usePage(t.common.newStory);
  return (
    <>
      <Link className="back-link" to="/">
        ← {t.common.back}
      </Link>
      <h1 ref={heading} tabIndex={-1}>
        {t.choose.title}
      </h1>
      <div className="choose">
        <Link className="choose__card choose__card--problem" to="/neu/problem">
          <Clock size={40} aria-hidden="true" />
          <strong>{t.common.problemCta}</strong>
          <span>{t.choose.problemText}</span>
        </Link>
        <Link className="choose__card choose__card--positive" to="/neu/lichtblick">
          <Sun size={40} />
          <strong>{t.common.positiveCta}</strong>
          <span>{t.choose.positiveText}</span>
        </Link>
      </div>
    </>
  );
}
