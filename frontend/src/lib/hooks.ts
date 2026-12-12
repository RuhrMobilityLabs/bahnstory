import { useEffect, useRef, useState } from "react";
import { useT } from "../i18n";

let firstPage = true;

/** Set the document title and move focus to the page heading after client-side
 * navigation (WCAG 2.4.3). On the initial page load focus stays at the document start. */
export function usePage(title: string, options: { ready?: boolean; focus?: boolean } = {}) {
  const { ready = true, focus = true } = options;
  const { t } = useT();
  const heading = useRef<HTMLHeadingElement>(null);
  const done = useRef(false);
  useEffect(() => {
    document.title = title ? `${title} – ${t.meta.titleSuffix}` : `bahnstory – ${t.meta.tagline}`;
  }, [title, t]);
  useEffect(() => {
    // Wait until the real heading is rendered (not a loading placeholder).
    if (!ready || done.current) return;
    done.current = true;
    if (firstPage) {
      firstPage = false;
      return;
    }
    window.scrollTo(0, 0);
    if (focus) heading.current?.focus({ preventScroll: true });
  }, [ready, focus]);
  return heading;
}

export function useDebounced<T>(value: T, ms: number): T {
  const [debounced, setDebounced] = useState(value);
  useEffect(() => {
    const t = window.setTimeout(() => setDebounced(value), ms);
    return () => window.clearTimeout(t);
  }, [value, ms]);
  return debounced;
}

/** Load data with loading/error state; `reload` re-runs the loader. */
export function useLoad<T>(loader: () => Promise<T>, deps: unknown[]) {
  const [state, setState] = useState<{ data: T | null; error: Error | null; loading: boolean }>({
    data: null,
    error: null,
    loading: true,
  });
  const [nonce, setNonce] = useState(0);
  useEffect(() => {
    let active = true;
    setState((s) => ({ ...s, loading: true, error: null }));
    loader().then(
      (data) => active && setState({ data, error: null, loading: false }),
      (error: Error) => active && setState({ data: null, error, loading: false }),
    );
    return () => {
      active = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [...deps, nonce]);
  return { ...state, reload: () => setNonce((n) => n + 1) };
}
