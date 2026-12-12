// UI language (V11, ADR-013): German is the source dictionary, English has the same type.
// Default: stored choice, otherwise German if the browser prefers German, otherwise English.

import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import { setFormatLang } from "../lib/format";
import { de, type Messages } from "./de";
import { en } from "./en";

export type Lang = "de" | "en";

const STORAGE_KEY = "bahnstory.lang";
const DICTIONARIES: Record<Lang, Messages> = { de, en };

export function detectLang(): Lang {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    if (stored === "de" || stored === "en") return stored;
  } catch {
    // storage disabled
  }
  const preferred = typeof navigator !== "undefined" ? (navigator.languages ?? [navigator.language]) : [];
  for (const tag of preferred) {
    const base = tag?.toLowerCase().split("-")[0];
    if (base === "de") return "de";
    if (base === "en") return "en";
  }
  return preferred.length ? "en" : "de";
}

interface LangContextValue {
  lang: Lang;
  t: Messages;
  setLang: (lang: Lang) => void;
}

const LangContext = createContext<LangContextValue>({ lang: "de", t: de, setLang: () => {} });

export function LangProvider({ children, initial }: { children: ReactNode; initial?: Lang }) {
  const [lang, setLangState] = useState<Lang>(() => initial ?? detectLang());
  // Formatting helpers read the language from a module variable; set it before children render.
  setFormatLang(lang);
  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);
  const setLang = useCallback((next: Lang) => {
    try {
      localStorage.setItem(STORAGE_KEY, next);
    } catch {
      // the choice then only lasts for this page view
    }
    setLangState(next);
  }, []);
  const value = useMemo(() => ({ lang, t: DICTIONARIES[lang], setLang }), [lang, setLang]);
  return <LangContext.Provider value={value}>{children}</LangContext.Provider>;
}

/** The dictionary of the current language, the language and its setter. */
export function useT() {
  return useContext(LangContext);
}

/** User-facing text for an API error. German keeps the (more specific) server message;
 * English maps the error code to its own text. */
export function errorText(t: Messages, lang: Lang, error: unknown): string {
  const e = error as { code?: string; message?: string; status?: number } | null;
  const code = e?.code ?? "";
  if (code === "network") return t.errors.network;
  if (lang === "de" && e?.message) return e.message;
  const mapped = (t.errors.codes as Record<string, string>)[code];
  return mapped ?? t.errors.generic;
}
