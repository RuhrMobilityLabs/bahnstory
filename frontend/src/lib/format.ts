// Display formats (original design system §8): 24 h, Euro, in the UI language.
// The language is set by the LangProvider (src/i18n) before the tree renders.

type Lang = "de" | "en";

let lang: Lang = "de";

const LOCALES: Record<Lang, string> = { de: "de-DE", en: "en-GB" };

const formatters = {
  de: makeFormatters("de"),
  en: makeFormatters("en"),
};

function makeFormatters(l: Lang) {
  const locale = LOCALES[l];
  return {
    date: new Intl.DateTimeFormat(locale, { weekday: "short", day: "numeric", month: "short", year: "numeric", timeZone: "UTC" }),
    dateLong: new Intl.DateTimeFormat(locale, { day: "numeric", month: "long", year: "numeric" }),
    dateShort: new Intl.DateTimeFormat(locale, { day: "numeric", month: "numeric", year: "numeric", timeZone: "UTC" }),
    month: new Intl.DateTimeFormat(locale, { month: "long", year: "numeric", timeZone: "UTC" }),
    monthShort: new Intl.DateTimeFormat(locale, { month: "short", timeZone: "UTC" }),
    euro: new Intl.NumberFormat(locale, { style: "currency", currency: "EUR" }),
    number: new Intl.NumberFormat(locale, { maximumFractionDigits: 0 }),
  };
}

export function setFormatLang(next: Lang) {
  lang = next;
}

export function getFormatLang(): Lang {
  return lang;
}

const f = () => formatters[lang];

/** "1 h 22 min", "45 min", "0 min" */
export function duration(minutes: number): string {
  const m = Math.round(Math.abs(minutes));
  const h = Math.floor(m / 60);
  const rest = m % 60;
  if (h === 0) return `${rest} min`;
  return rest === 0 ? `${h} h` : `${h} h ${rest} min`;
}

/** "+46 min", "+1 h 5 min", "−5 min", "pünktlich" */
export function delay(minutes: number): string {
  if (minutes === 0) return lang === "de" ? "pünktlich" : "on time";
  return `${minutes > 0 ? "+" : "−"}${duration(minutes)}`;
}

/** Screen-reader friendly delay: "46 Minuten verspätet" / "46 minutes late" */
export function delaySpoken(minutes: number): string {
  if (minutes === 0) return lang === "de" ? "pünktlich" : "on time";
  const m = Math.abs(minutes);
  const h = Math.floor(m / 60);
  const rest = m % 60;
  const words =
    lang === "de"
      ? { h: ["Stunde", "Stunden"], m: ["Minute", "Minuten"], late: "verspätet", early: "zu früh" }
      : { h: ["hour", "hours"], m: ["minute", "minutes"], late: "late", early: "early" };
  const parts = [h ? `${h} ${words.h[h === 1 ? 0 : 1]}` : "", rest ? `${rest} ${words.m[rest === 1 ? 0 : 1]}` : ""].filter(Boolean);
  return `${parts.join(" ")} ${minutes > 0 ? words.late : words.early}`;
}

const utc = (isoDate: string) => new Date(`${isoDate}T00:00:00Z`);

/** "YYYY-MM-DD" → "Mi., 2. Dez. 2026" */
export function travelDate(isoDate: string): string {
  const d = utc(isoDate);
  return Number.isNaN(d.getTime()) ? isoDate : f().date.format(d);
}

/** "YYYY-MM-DD" → "2.12.2026" */
export function shortDate(isoDate: string): string {
  const d = utc(isoDate);
  return Number.isNaN(d.getTime()) ? isoDate : f().dateShort.format(d);
}

/** RFC 3339 timestamp → "2. Dezember 2026" (local time) */
export function longDate(timestamp: string): string {
  const d = new Date(timestamp);
  return Number.isNaN(d.getTime()) ? timestamp : f().dateLong.format(d);
}

/** "YYYY-MM" → "Dezember 2026" */
export function monthName(ym: string): string {
  const d = utc(`${ym}-01`);
  return Number.isNaN(d.getTime()) ? ym : f().month.format(d);
}

/** "YYYY-MM" → "Dez." */
export function monthShort(ym: string): string {
  const d = utc(`${ym}-01`);
  return Number.isNaN(d.getTime()) ? ym : f().monthShort.format(d);
}

export function money(cents: number): string {
  return f().euro.format(cents / 100);
}

export function int(n: number): string {
  return f().number.format(n);
}

export function percent(part: number, total: number): string {
  return total ? `${int(Math.round((part / total) * 100))} %` : "–";
}

/** Parse a German or English money input ("12,50", "12.50", "1.234,5") into cents. */
export function parseMoney(input: string): number | null {
  let s = input.trim().replace(/\s|€/g, "");
  if (!s) return null;
  if (s.includes(",")) s = s.replace(/\./g, "").replace(",", ".");
  if (!/^\d+(\.\d{1,2})?$/.test(s)) return null;
  return Math.round(Number(s) * 100);
}

/** Cents → input value "12,50" (German) or "12.50" (English) */
export function moneyInput(cents: number | null | undefined): string {
  if (cents === null || cents === undefined) return "";
  const s = (cents / 100).toFixed(2);
  return lang === "de" ? s.replace(".", ",") : s;
}

/** Today in local time as YYYY-MM-DD. */
export function todayIso(): string {
  const now = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}
