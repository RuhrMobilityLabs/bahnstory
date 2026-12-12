// /storys – all stories with search, kind filter and the shared filters (V1, V2).
// Cursor pagination: 20 per page, the total comes with the first page.

import { ChevronDown, Search } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { Link, useSearchParams } from "react-router";
import { FilterFields, activeFilters, filterFromParams, filterToParams } from "../components/FilterFields";
import { Notice } from "../components/Notice";
import { StoryCard, StoryCardSkeleton } from "../components/StoryCard";
import { errorText, useT } from "../i18n";
import { api } from "../lib/api";
import { int } from "../lib/format";
import { useDebounced, usePage } from "../lib/hooks";
import type { Filter, Kind, Story } from "../lib/types";

export function Stories() {
  const { t, lang } = useT();
  const heading = usePage(t.list.title);
  const listRef = useRef<HTMLUListElement>(null);
  const [params, setParams] = useSearchParams();
  const kind = (["problem", "positive"].includes(params.get("art") ?? "") ? params.get("art") : "") as Kind | "";
  const filter = useMemo(() => filterFromParams(params), [params]);
  const filterKey = JSON.stringify(filter);
  const [q, setQ] = useState(params.get("q") ?? "");
  const query = useDebounced(q, 300).trim();
  const [showFilters, setShowFilters] = useState(() => activeFilters(filter) > 0);

  const [items, setItems] = useState<Story[]>([]);
  const [cursor, setCursor] = useState<string | null>(null);
  const [total, setTotal] = useState<number | null>(null);
  const [loading, setLoading] = useState(true);
  const [loadingMore, setLoadingMore] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  // Keep the search in the URL so results can be shared and survive "back".
  useEffect(() => {
    if ((params.get("q") ?? "") === query) return;
    const next = new URLSearchParams(params);
    if (query) next.set("q", query);
    else next.delete("q");
    setParams(next, { replace: true });
  }, [query, params, setParams]);

  useEffect(() => {
    let active = true;
    setLoading(true);
    setError(null);
    api.list({ kind, q: query, ...filter }).then(
      (page) => {
        if (!active) return;
        setItems(page.items);
        setCursor(page.next_cursor);
        setTotal(page.total ?? null);
        setLoading(false);
      },
      (e: Error) => {
        if (!active) return;
        setError(errorText(t, lang, e));
        setLoading(false);
      },
    );
    return () => {
      active = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [kind, query, filterKey, attempt]);

  const loadMore = async () => {
    if (!cursor) return;
    setLoadingMore(true);
    try {
      const page = await api.list({ kind, q: query, cursor, ...filter });
      const firstNew = items.length;
      setItems((prev) => [...prev, ...page.items]);
      setCursor(page.next_cursor);
      // The button may disappear; continue at the first newly loaded story.
      requestAnimationFrame(() => listRef.current?.querySelectorAll<HTMLAnchorElement>("li a")[firstNew]?.focus());
    } catch (e) {
      setError(errorText(t, lang, e));
    } finally {
      setLoadingMore(false);
    }
  };

  const setKind = (value: Kind | "") => {
    const next = new URLSearchParams(params);
    if (value) next.set("art", value);
    else next.delete("art");
    setParams(next, { replace: true });
  };

  const setFilter = (f: Filter) => setParams(filterToParams(f, params), { replace: true });
  const resetFilters = () => setFilter({});
  const active = activeFilters(filter);

  const kinds: { value: Kind | ""; label: string }[] = [
    { value: "", label: t.list.kinds.all },
    { value: "problem", label: t.list.kinds.problem },
    { value: "positive", label: t.list.kinds.positive },
  ];

  const resultText = loading
    ? t.list.loading
    : error
      ? ""
      : total !== null
        ? t.list.found(total)
        : cursor
          ? t.list.foundAtLeast(items.length)
          : t.list.found(items.length);
  const searching = !!query || active > 0;

  return (
    <>
      <Link className="back-link" to="/">
        ← {t.common.back}
      </Link>
      <h1 ref={heading} tabIndex={-1}>
        {t.list.title}
      </h1>

      <form className="search" role="search" onSubmit={(e) => e.preventDefault()}>
        <label htmlFor="search" className="sr-only">
          {t.home.searchLabel}
        </label>
        <Search size={20} aria-hidden="true" />
        <input
          id="search"
          className="input"
          type="search"
          placeholder={t.home.searchPlaceholder}
          value={q}
          maxLength={100}
          onChange={(e) => setQ(e.target.value)}
          enterKeyHint="search"
        />
      </form>

      <div className="filters" role="group" aria-label={t.list.kindFilter}>
        {kinds.map((f) => (
          <button key={f.value} type="button" aria-pressed={kind === f.value} onClick={() => setKind(f.value)}>
            {f.label}
          </button>
        ))}
      </div>

      <div className="filter-toggle">
        <button
          type="button"
          className="btn btn--link"
          aria-expanded={showFilters}
          aria-controls="more-filters"
          onClick={() => setShowFilters((v) => !v)}
        >
          <ChevronDown size={20} aria-hidden="true" className="details__chevron" />
          {t.filter.more}
          {active > 0 && <span className="filter-toggle__count"> · {t.filter.active(active)}</span>}
        </button>
        {active > 0 && (
          <button type="button" className="btn btn--link" onClick={resetFilters}>
            {t.filter.reset}
          </button>
        )}
      </div>
      <div id="more-filters" className="panel filter-panel" hidden={!showFilters}>
        {showFilters && <FilterFields filter={filter} onChange={setFilter} idPrefix="lf" />}
      </div>

      <p className="result-count" role="status">
        {resultText}
      </p>

      {error && (
        <Notice tone="error">
          <p>{error}</p>
          <button type="button" className="btn btn--link" onClick={() => setAttempt((n) => n + 1)}>
            {t.common.retry}
          </button>
        </Notice>
      )}

      <ul className="story-list" aria-busy={loading} ref={listRef}>
        {loading ? [0, 1, 2].map((i) => <StoryCardSkeleton key={i} />) : items.map((s) => <StoryCard key={s.id} story={s} />)}
      </ul>

      {!loading && !error && items.length === 0 && (
        <div className="empty">
          {searching ? (
            <p>{t.list.nothingFound}</p>
          ) : kind === "positive" ? (
            <>
              <p>{t.list.emptyPositive}</p>
              <Link className="btn btn--good" to="/neu/lichtblick">
                {t.common.positiveCta}
              </Link>
            </>
          ) : (
            <>
              <p>{t.home.empty}</p>
              <Link className="btn btn--signal" to="/neu">
                {t.common.newStory}
              </Link>
            </>
          )}
        </div>
      )}

      {cursor && !loading && (
        <div className="list-more">
          <button type="button" className="btn" onClick={loadMore} disabled={loadingMore}>
            {loadingMore ? t.common.loading : t.list.loadMore}
          </button>
          {total !== null && (
            <p className="small muted">
              {int(items.length)} / {int(total)}
            </p>
          )}
        </div>
      )}
    </>
  );
}
