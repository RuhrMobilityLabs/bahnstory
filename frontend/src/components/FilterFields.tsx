// Shared filters (V2): travel date range, place and line. Kept in the URL by the pages.

import { useEffect, useRef, useState } from "react";
import { useT } from "../i18n";
import { useDebounced } from "../lib/hooks";
import type { Filter } from "../lib/types";
import { TextField } from "./Fields";
import { PlaceInput } from "./PlaceInput";

const KEYS = ["from", "to", "place", "line"] as const;

export function filterFromParams(params: URLSearchParams): Filter {
  const filter: Filter = {};
  for (const key of KEYS) {
    const value = params.get(key)?.trim();
    if (value) filter[key] = value;
  }
  return filter;
}

/** Copy the filter into URL parameters (other parameters are kept). */
export function filterToParams(filter: Filter, params: URLSearchParams): URLSearchParams {
  const next = new URLSearchParams(params);
  for (const key of KEYS) {
    const value = filter[key]?.trim();
    if (value) next.set(key, value);
    else next.delete(key);
  }
  return next;
}

export const activeFilters = (filter: Filter) => KEYS.filter((k) => filter[k]).length;

const DATE = /^\d{4}-\d{2}-\d{2}$/;

export function FilterFields({ filter, onChange, idPrefix }: { filter: Filter; onChange: (f: Filter) => void; idPrefix: string }) {
  const { t } = useT();
  const [from, setFrom] = useState(filter.from ?? "");
  const [to, setTo] = useState(filter.to ?? "");
  const [place, setPlace] = useState(filter.place ?? "");
  const [line, setLine] = useState(filter.line ?? "");
  const debouncedPlace = useDebounced(place, 400);
  const debouncedLine = useDebounced(line, 400);
  const rangeError = DATE.test(from) && DATE.test(to) && from > to ? t.filter.rangeError : undefined;

  // Follow outside changes (reset, back/forward navigation).
  const last = useRef(filter);
  useEffect(() => {
    if (JSON.stringify(last.current) === JSON.stringify(filter)) return;
    last.current = filter;
    setFrom(filter.from ?? "");
    setTo(filter.to ?? "");
    setPlace(filter.place ?? "");
    setLine(filter.line ?? "");
  }, [filter]);

  useEffect(() => {
    // Wait until typing has settled, so stale debounced text never overrides a reset.
    if (rangeError || place !== debouncedPlace || line !== debouncedLine) return;
    const next: Filter = {
      from: DATE.test(from) ? from : undefined,
      to: DATE.test(to) ? to : undefined,
      place: debouncedPlace.trim() || undefined,
      line: debouncedLine.trim() || undefined,
    };
    const clean = Object.fromEntries(Object.entries(next).filter(([, v]) => v)) as Filter;
    if (JSON.stringify(clean) === JSON.stringify(last.current)) return;
    last.current = clean;
    onChange(clean);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [from, to, place, line, debouncedPlace, debouncedLine, rangeError]);

  return (
    <div className="filter-fields">
      <div className="row2">
        <TextField
          id={`${idPrefix}-from`}
          label={t.filter.from}
          type="date"
          min="2000-01-01"
          value={from}
          onChange={(e) => setFrom(e.target.value)}
        />
        <TextField
          id={`${idPrefix}-to`}
          label={t.filter.to}
          type="date"
          min="2000-01-01"
          value={to}
          onChange={(e) => setTo(e.target.value)}
          error={rangeError}
        />
      </div>
      <div className="row2 row2--stack-sm">
        <PlaceInput id={`${idPrefix}-place`} label={t.filter.place} hint={t.filter.placeHint} value={place} onChange={setPlace} />
        <TextField
          id={`${idPrefix}-line`}
          label={t.filter.line}
          placeholder={t.filter.linePlaceholder}
          maxLength={20}
          autoComplete="off"
          autoCapitalize="characters"
          value={line}
          onChange={(e) => setLine(e.target.value)}
        />
      </div>
    </div>
  );
}
