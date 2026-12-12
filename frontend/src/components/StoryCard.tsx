import { Link } from "react-router";
import { useT } from "../i18n";
import type { Messages } from "../i18n/de";
import { delaySpoken, travelDate } from "../lib/format";
import type { Story } from "../lib/types";
import { DurationBars } from "./DurationBars";
import { Sun } from "./Logo";
import { RouteName } from "./RouteName";

export function modeLine(t: Messages, story: Story) {
  return [t.labels.modeShort[story.mode], story.line].filter(Boolean).join(" ");
}

export const reasonClass = (r: string) =>
  r === "cancelled" || r === "partial_cancellation" ? "badge--cancel" : r === "delay" ? "badge--late" : "";

/** Badges for reasons and alternatives; colour is never the only signal (text label). */
export function ProblemBadges({ story, limit }: { story: Story; limit?: number }) {
  const { t } = useT();
  const badges = [
    ...story.reasons.map((r) => ({
      key: `r-${r}`,
      label: t.labels.reasonShort[r],
      cls: reasonClass(r),
    })),
    ...story.alternatives.map((a) => ({
      key: `a-${a}`,
      label: t.labels.alternativeShort[a],
      cls: a === "rail_replacement" ? "badge--sev" : "",
    })),
  ].slice(0, limit);
  return (
    <ul className="badges" aria-label={t.card.whatHappened}>
      {badges.map((b) => (
        <li key={b.key} className={`badge ${b.cls}`}>
          {b.label}
        </li>
      ))}
    </ul>
  );
}

function delayFigure(t: Messages, story: Story): { figure: string; label: string; long?: boolean } {
  const d = story.delay_minutes;
  if (story.alternatives.includes("none")) return { figure: "—", label: t.card.notTravelled };
  if (d === null) return { figure: "?", label: "" };
  if (d === 0) return { figure: "0", label: t.card.onTime };
  if (d < 0) return { figure: `−${-d}`, label: t.card.minEarlier };
  if (d < 100) return { figure: `+${d}`, label: t.card.min };
  const h = Math.floor(d / 60);
  return { figure: `+${h}:${String(d % 60).padStart(2, "0")}`, label: t.card.hours, long: true };
}

function spokenSummary(t: Messages, story: Story) {
  if (story.kind === "positive") return t.common.positive;
  if (story.alternatives.includes("none")) return t.card.notTravelled;
  return story.delay_minutes === null ? "" : delaySpoken(story.delay_minutes);
}

export function StoryCard({ story }: { story: Story }) {
  const { t } = useT();
  const positive = story.kind === "positive";
  const figure = positive ? null : delayFigure(t, story);
  return (
    <li className={`story-card${positive ? " story-card--positive" : ""}`}>
      <div className="story-card__main">
        <h3 className="story-card__title">
          <Link className="story-card__link" to={`/story/${story.id}`}>
            <RouteName origin={story.origin} destination={story.destination} />
            <span className="sr-only">, {spokenSummary(t, story)}</span>
          </Link>
        </h3>
        <p className="story-card__meta">
          {travelDate(story.date)} · {modeLine(t, story)}
          {!positive && story.planned_departure && (
            <>
              {" "}
              · <span className="num">{story.planned_departure}–{story.planned_arrival}</span>
            </>
          )}
        </p>
        {positive ? (
          story.tags.length > 0 && (
            <ul className="badges" aria-label={t.card.whatWasGood}>
              {story.tags.slice(0, 3).map((tag) => (
                <li key={tag} className="badge badge--good">
                  {t.labels.tags[tag]}
                </li>
              ))}
              {story.tags.length > 3 && <li className="badge badge--good">+{story.tags.length - 3}</li>}
            </ul>
          )
        ) : (
          <>
            <ProblemBadges story={story} limit={4} />
            <DurationBars planned={story.planned_minutes} actual={story.actual_minutes} didNotTravel={story.alternatives.includes("none")} />
          </>
        )}
        {story.comment && <p className="story-card__comment">{story.comment}</p>}
      </div>
      <div className="story-card__stub" aria-hidden="true">
        {positive ? (
          <>
            <Sun size={38} />
            <span className="story-card__figure-label">{t.common.positive}</span>
          </>
        ) : (
          <>
            <span className={`story-card__figure${figure!.long ? " story-card__figure--long" : ""}`}>{figure!.figure}</span>
            <span className="story-card__figure-label">{figure!.label}</span>
          </>
        )}
      </div>
    </li>
  );
}

export function StoryCardSkeleton() {
  return <li className="skeleton" aria-hidden="true" />;
}

/** Loading placeholder with a text alternative. */
export function LoadingBlock({ label, height }: { label: string; height?: number }) {
  return (
    <div role="status">
      <span className="sr-only">{label}</span>
      <div className="skeleton" style={height ? { height } : undefined} aria-hidden="true" />
    </div>
  );
}
