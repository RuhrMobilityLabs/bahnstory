import { useT } from "../i18n";
import { duration } from "../lib/format";

interface Props {
  planned: number | null;
  actual: number | null;
  /** The traveller gave up: there is no actual duration. */
  didNotTravel?: boolean;
  large?: boolean;
  /** Row labels; default "Soll"/"Ist". */
  labels?: [string, string];
}

/** Plan vs. reality (DS-C16). The bars are decorative; the values are text. */
export function DurationBars({ planned, actual, didNotTravel, large, labels }: Props) {
  const { t } = useT();
  if (planned === null) return null;
  const [plannedLabel, actualLabel] = labels ?? [t.card.planned, t.card.actual];
  const max = Math.max(planned, actual ?? 0, 1);
  const pct = (v: number) => `${Math.max(2, Math.round((v / max) * 100))}%`;
  return (
    <div className={`bars${large ? " bars--large" : ""}`}>
      <div className="bars__row">
        <span className="bars__label">
          {plannedLabel}
          <span className="sr-only">: </span>
        </span>
        <div className="bars__track" aria-hidden="true">
          <div className="bars__fill" style={{ width: pct(planned) }} />
        </div>
        <span className="bars__value">{duration(planned)}</span>
      </div>
      <div className="bars__row">
        <span className="bars__label">
          {actualLabel}
          <span className="sr-only">: </span>
        </span>
        <div className="bars__track" aria-hidden="true">
          {actual !== null && <div className="bars__fill bars__fill--actual" style={{ width: pct(actual) }} />}
          {didNotTravel && <div className="bars__fill bars__fill--none" style={{ width: "100%" }} />}
        </div>
        <span className="bars__value">{actual !== null ? duration(actual) : didNotTravel ? t.card.notTravelled : "–"}</span>
      </div>
    </div>
  );
}
