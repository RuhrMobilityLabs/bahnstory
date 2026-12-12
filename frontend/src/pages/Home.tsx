// Home (V1): hero, key figures, records of the month, the 5 newest stories and links to
// the full list and the statistics. It never loads all stories.

import { ArrowRight, ChartColumn, Search, Trophy } from "lucide-react";
import { useState } from "react";
import { Link, useLocation, useNavigate } from "react-router";
import { Notice } from "../components/Notice";
import { RouteName } from "../components/RouteName";
import { StatsPanel } from "../components/StatsPanel";
import { StoryCard, StoryCardSkeleton } from "../components/StoryCard";
import { errorText, useT } from "../i18n";
import { api } from "../lib/api";
import { delay, duration, monthName } from "../lib/format";
import { useLoad, usePage } from "../lib/hooks";
import type { Stats } from "../lib/types";

const LATEST = 5;

export function Home() {
  const { t, lang } = useT();
  const deleted = (useLocation().state as { notice?: string } | null)?.notice === "deleted";
  const heading = usePage("", { focus: !deleted });
  const navigate = useNavigate();
  const [q, setQ] = useState("");
  const stats = useLoad(() => api.stats(), []);
  const latest = useLoad(() => api.list({ limit: LATEST }), []);
  const total = stats.data ? stats.data.problems + stats.data.positives : null;

  const search = (e: React.FormEvent) => {
    e.preventDefault();
    const query = q.trim();
    navigate(query ? `/storys?q=${encodeURIComponent(query)}` : "/storys");
  };

  return (
    <>
      {deleted && (
        <Notice tone="success" live autoFocus>
          <p>{t.home.deleted}</p>
        </Notice>
      )}
      <section className="hero">
        <h1 ref={heading} tabIndex={-1}>
          {t.meta.tagline}
        </h1>
        <p className="lede">{t.home.lede}</p>
        <div className="btn-row">
          <Link className="btn btn--signal" to="/neu/problem">
            {t.common.problemCta}
          </Link>
          <Link className="btn btn--good" to="/neu/lichtblick">
            {t.common.positiveCta}
          </Link>
        </div>
      </section>

      {stats.data ? (
        <>
          <StatsPanel stats={stats.data} />
          <Records stats={stats.data} />
        </>
      ) : stats.error ? null : (
        <div className="skeleton" style={{ height: 90 }} aria-hidden="true" />
      )}
      <p className="more-link">
        <Link to="/statistik">
          <ChartColumn size={18} aria-hidden="true" /> {t.home.statsLink}
        </Link>
      </p>

      <form className="search search--home" role="search" onSubmit={search}>
        <label htmlFor="home-search" className="sr-only">
          {t.home.searchLabel}
        </label>
        <Search size={20} aria-hidden="true" />
        <input
          id="home-search"
          className="input"
          type="search"
          placeholder={t.home.searchPlaceholder}
          value={q}
          maxLength={100}
          onChange={(e) => setQ(e.target.value)}
          enterKeyHint="search"
        />
        <button type="submit" className="btn search__submit">
          {t.home.searchButton}
        </button>
      </form>

      <section aria-labelledby="latest-title">
        <h2 id="latest-title" style={{ marginTop: 20 }}>
          {t.home.latest}
        </h2>
        {latest.error && (
          <Notice tone="error">
            <p>{errorText(t, lang, latest.error)}</p>
            <button type="button" className="btn btn--link" onClick={latest.reload}>
              {t.common.retry}
            </button>
          </Notice>
        )}
        <ul className="story-list" aria-busy={latest.loading}>
          {latest.loading
            ? [0, 1, 2].map((i) => <StoryCardSkeleton key={i} />)
            : latest.data?.items.map((s) => <StoryCard key={s.id} story={s} />)}
        </ul>
        {latest.data && latest.data.items.length === 0 && (
          <div className="empty">
            <p>{t.home.empty}</p>
            <Link className="btn btn--signal" to="/neu">
              {t.common.newStory}
            </Link>
          </div>
        )}
        {latest.data && latest.data.items.length > 0 && (
          <p className="more-link more-link--center">
            <Link className="btn" to="/storys">
              {t.home.allStories(total)} <ArrowRight size={18} aria-hidden="true" />
            </Link>
          </p>
        )}
      </section>
    </>
  );
}

/** Records of the current month (V4, F6.3). */
function Records({ stats }: { stats: Stats }) {
  const { t } = useT();
  const { biggest_delay: story, top_place: place, month } = stats.records;
  if (!story && !place) return null;
  return (
    <section className="records" aria-labelledby="records-title">
      <h2 id="records-title" className="records__title">
        <Trophy size={20} aria-hidden="true" /> {t.home.recordsTitle(monthName(month))}
      </h2>
      <dl className="records__grid">
        {story && (
          <div className="record">
            <dt>{t.home.recordDelay}</dt>
            <dd>
              <span className="record__figure">{delay(story.delay_minutes)}</span>
              <Link to={`/story/${story.id}`} className="record__link">
                <RouteName origin={story.origin} destination={story.destination} />
                {story.line && <span className="muted"> · {story.line}</span>}
              </Link>
            </dd>
          </div>
        )}
        {place && (
          <div className="record">
            <dt>{t.home.recordPlace}</dt>
            <dd>
              <span className="record__figure">{place.name}</span>
              <span className="muted">{t.home.recordPlaceText(duration(place.delay_minutes), place.stories)}</span>
            </dd>
          </div>
        )}
      </dl>
    </section>
  );
}
