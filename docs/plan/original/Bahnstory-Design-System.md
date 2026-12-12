# Bahnstory – Design System

Bezüge (F…, S…, C…) beziehen sich auf `Bahnstory-Spezifikation.md`.

## 1. Prinzipien

- **D1 Soll gegen Ist:** Jede Ansicht macht den Unterschied zwischen Plan und Realität sichtbar (Zeitbalken, große Verspätungszahl).
- **D2 Fahrkarte & Anzeigetafel:** Karten mit Abriss-Linie, kondensierte Ziffern, klare Signalfarbe.
- **D3 Ehrlich, mit trockenem Humor:** Texte kurz, sachlich, nie zynisch.
- **D4 Daumen zuerst:** Mobile-first, eine Spalte, große Ziele, wichtigste Aktion unten erreichbar.
- **D5 Zwei Stimmungen:** Orange = Verspätung/Ärger, Indigo + Sonne = Lichtblick. Nie mischen.

## 2. Logo

| Datei | Inhalt | Einsatz |
|---|---|---|
| `bahnstory-logo.svg` | Bildmarke | Favicon, App-Icon, Avatar |
| `bahnstory-wordmark.svg` | Bildmarke + Schriftzug | Kopfleiste, PDF-Titel, Social |

- **Idee:** Sprechblase (Story) = Zugfront (zwei Fenster, zwei Scheinwerfer) auf dunklem Quadrat.
- **Mindestgröße:**
  - Bildmarke: 16 px
  - Wortmarke: 120 px Breite
- **Schutzraum:** ¼ der Markenbreite rundum.
- **Farben fix:** `#151515` + `#FF5A1F`. Nicht umfärben, nicht verzerren, keine Effekte.
- **Wortmarke:** Text vor Produktion in Pfade umwandeln (Schrift nicht überall vorhanden).
- **Dunkel:** Wortmarke schaltet die Schrift auf `#F1F0EC` um.
- **Favicon-Set:**
  - `favicon.svg`
  - `favicon.ico` (16/32)
  - `apple-touch-icon.png` (180)
  - PWA-Icons 192/512 (maskable: Quadrat ohne Rundung, Marke auf 80 %)

## 3. Farben (Tokens)

Namen als CSS-Variablen `--bs-*`, umgesetzt mit `light-dark()`.

### 3.1 Basis

| Token | Hell | Dunkel | Einsatz |
|---|---|---|---|
| `bg` | `#F6F5F2` | `#121316` | Seitenhintergrund |
| `surface` | `#FFFFFF` | `#1C1D22` | Karten, Eingaben |
| `surface-soft` | `#EFEEE9` | `#24252B` | Kacheln, Zebra, Track |
| `line` | `#E2E0DA` | `#2E2F36` | Rahmen, Trenner |
| `ink` | `#151515` | `#F1F0EC` | Text, Primär-Button |
| `ink-muted` | `#66666C` | `#A2A2AB` | Sekundärtext (≥ 5:1) |

### 3.2 Marke & Semantik

| Token | Hell | Dunkel | Einsatz |
|---|---|---|---|
| `signal` | `#FF5A1F` | `#FF5A1F` | Flächen, große Zahlen ≥ 24 px, Logo, Ist-Ankunft |
| `signal-text` | `#C63A05` | `#FF8A5C` | Orange **Text** (≥ 4,8:1) |
| `on-signal` | `#151515` | `#151515` | Text auf Orange (5,9:1) |
| `good` | `#3A3F9A` | `#9AA0FF` | Lichtblicke, Fokusring, Links |
| `on-good` | `#FFFFFF` | `#121316` | Text auf Indigo |
| `sun` | `#F2B705` | `#F2B705` | Nur Sonnen-Symbol |

**Regel:** `signal` nie für normalen Text auf Hell (3,1:1); dann `signal-text`.

### 3.3 Status

| Token | Wert | Text darauf | Bedeutung |
|---|---|---|---|
| `st-ok` | `#1B7A4B` | Weiß | Pünktlich, Erstattet |
| `st-late` | `#FF5A1F` | `#151515` | Verspätet |
| `st-cancel` | `#B3261E` | Weiß | Ausgefallen, Nicht erstattet |
| `st-sev` | `#E09A00` | `#111111` | SEV, Beantragt |

### 3.4 Verkehrsmittel

| Token | Wert | Typ |
|---|---|---|
| `tr-fern` | `#D23434` | Fernzug |
| `tr-regio` | `#A8325F` | Regionalzug |
| `tr-sbahn` | `#1B7A4B` | S-Bahn |
| `tr-oepnv` | `#2C6BC4` | ÖPNV |
| `tr-sev` | `#E09A00` | SEV (Text dunkel) |
| `tr-auto` | `#6D6F78` | Auto |
| `tr-taxi` | `#2B2B2B` | Taxi (im Dunkelmodus mit `line`-Rahmen) |
| `tr-rad` | `#7D55E0` | Fahrrad/Scooter |

Alle außer SEV mit weißem Text ≥ 4,5:1. Farbe nie allein: immer mit Label.

## 4. Typografie

- **Display/Ziffern:** Barlow Condensed 600/700.
- **Text/UI:** Barlow 400/500/600.
- **Fallback:** `system-ui, sans-serif`. Selbst hosten (DSGVO, keine Google-Fonts-Requests).
- **Zahlen und Zeiten:** `font-variant-numeric: tabular-nums`; nie umbrechen.

| Token | Größe / Zeile | Schrift | Einsatz |
|---|---|---|---|
| `display` | clamp(48–72) / 1.0 | Condensed 700 | Verspätung in Detail |
| `h1` | clamp(32–46) / 1.05 | Condensed 700 | Seitentitel |
| `h2` | 22–24 / 1.1 | Condensed 600 | Panel-Titel |
| `h3` | 20–24 / 1.1 | Condensed 600 | Karten-Titel |
| `figure` | 26–34 / 1.0 | Condensed 700 | Kennzahlen |
| `body` | 16 / 1.5 | Barlow 400 | Fließtext, Eingaben |
| `lede` | 17 / 1.5 | Barlow 400 | Einleitung |
| `label` | 14 / 1.4 | Barlow 600 | Formularlabels |
| `caption` | 13 / 1.4 | Barlow 400 | Meta, Hinweise (Minimum) |

- Groß/klein normal (keine Versalien-Labels), `text-wrap: balance` für Titel.

## 5. Raster, Abstände, Formen

- **Abstände (4er-Raster):** `4 · 8 · 12 · 16 · 20 · 24 · 32 · 48`.
- **Seitenrand:** 16 px mobil, Inhalt max. 760 px.
- **Breakpoints:**

  | ab | Änderung |
  |---|---|
  | 600 px | Tabellen normal |
  | 700 px | Zwei Spalten, Kopfleisten-Button statt FAB |
  | 900 px | Sticky-Navigation |

- **Radien:**

  | Wert | Element |
  |---|---|
  | 8 px | Listeneinträge |
  | 10 px | Eingaben |
  | 12 px | Buttons, Hinweise |
  | 14 px | Kacheln, Verbindungskarten |
  | 18 px | Story-Karten, Panels |
  | 22 px | Lichtblick-Detail |
  | 999 px | Chips, Pills, FAB |

- **Tiefe:** flach mit 1-px-Rahmen. Schatten nur für FAB, Dropdown, aktiven Tab.
- **Bewegung:** 150–200 ms `ease-out`; nur Farbe, Deckkraft, Position. `prefers-reduced-motion` → aus.

## 6. Ikonen

- **Set:** Lucide (Outline, 2 px Strich, 20/24 px).
- **Eigene Symbole:**
  - Sonne (Lichtblick)
  - Uhr (Verspätung melden)
  - Logo
- Keine Emojis in der UI.
- Ikonen nur mit Text oder `aria-label`.

## 7. Komponenten

### Aktionen

| ID | Komponente | Spezifikation |
|---|---|---|
| DS-C1 | Button primär | `ink`-Fläche, `bg`-Text, 44 px hoch, Radius 12, 600 |
| DS-C2 | Button Signal | `signal`-Fläche, `on-signal`-Text; für „Neue Story“, „Speichern“ |
| DS-C3 | Button Lichtblick | `good`-Fläche, `on-good`-Text, optional Sonne 20 px |
| DS-C4 | Button sekundär | `surface`, 1 px `line` |
| DS-C5 | Link-Button | Ohne Rahmen, `good`-Text, „← Zurück“ |
| DS-C6 | FAB | 60 px rund, `signal`, „+“, unten rechts + Safe-Area; nur < 700 px |

### Eingaben

| ID | Komponente | Spezifikation |
|---|---|---|
| DS-C7 | Textfeld/Select/Textarea | 46 px, Radius 10, 16 px Text, Label darüber (14/600) |
| DS-C8 | Autocomplete | Liste unter Feld, max. 7, Treffer `signal-text` fett, Tastatur |
| DS-C9 | Segmentauswahl | Radio als Kacheln (2–4 Spalten); aktiv: `signal`-Rahmen + 10 % Tönung |
| DS-C10 | Chip-Auswahl | Checkbox-Pills; aktiv: `good`-Fläche |
| DS-C11 | Schrittleiste | 3 Tabs in `surface-soft`-Schiene, aktiv weiß + Schatten, sticky |

### Anzeige

| ID | Komponente | Spezifikation |
|---|---|---|
| DS-C12 | Verspätungskarte | Radius 18, Abriss-Linie gestrichelt 92 px vom rechten Rand, rechts `figure` in `signal-text` |
| DS-C13 | Lichtblick-Karte | Wie DS-C12, Fläche 6 % `good`, Sonne statt Zahl |
| DS-C14 | Zeitbalken | Zeilen „Soll“/„Ist“, Track `line` 2 px, Segmente 14 px in `tr-*`, Ankunftsstrich (`ink` bzw. `signal`) |
| DS-C15 | Kennzahl-Kachel | `surface`, Radius 14, `figure` + `caption` |
| DS-C16 | Vergleichsbalken | Soll `ink`, Ist `signal`, 14 px, Wert rechts |
| DS-C17 | Status-Badge | Pill, 13/600, Farben §3.3 |
| DS-C18 | Typ-Chip | Pill, `tr-*`-Fläche, 13/600 |
| DS-C19 | Hinweis | 9 % `good`-Tönung, Info-Symbol, 14 px |
| DS-C20 | Live-Leiste | `ink`-Fläche, Soll/Ist-Zeiten links, Verspätung `signal` rechts |
| DS-C21 | Filter-Pills | Pills mit Anzahl, aktiv `ink` |

### Zustände

| ID | Zustand | Spezifikation |
|---|---|---|
| DS-S1 | Leer | Zentrierter Satz + passende Aktion („Noch keine Lichtblicke …“) |
| DS-S2 | Fehler (Formular) | Unter dem Formular, `st-cancel`, 600, konkret („Bitte Start und Ziel angeben.“) |
| DS-S3 | Laden | Skeleton in `surface-soft`, keine Spinner über 300 ms ohne Text |
| DS-S4 | Rückmeldung | Inline-Statuszeile (`role="status"`) statt Toast |
| DS-S5 | Bestätigung | Inline-Buttons am Ort der Aktion (kein Browser-Dialog) |

## 8. Sprache & Formate

- **Ansprache:** „du“, kurz, aktiv.
- **Labels:** Satzanfang groß, sonst normal.

| Wert | Format | Beispiel |
|---|---|---|
| Verspätung | `+X min` / `+H h M min` | „+46 min“ |
| Dauer | `H h M min` | „1 h 22 min“ |
| Uhrzeit | 24 h `HH:MM` | „07:58“ |
| Datum | Wochentag kurz, Tag, Monat kurz, Jahr | „Mi., 2. Dez. 2026“ |
| Geld | de-DE, Euro | „38,50 €“ |
| Strecke | `Start → Ziel` | „Köln → Frankfurt (Main)“ |

## 9. Barrierefreiheit

- **Kontrast:** WCAG 2.2 AA (Text ≥ 4,5:1, große Zahlen/Grafik ≥ 3:1); Werte oben geprüft.
- **Fokus:** 3 px `good`-Ring, Abstand 2 px, immer sichtbar.
- **Ziele:** ≥ 44 × 44 px.
- **Farbe nie allein:** Status und Typ immer mit Text.
- **Struktur:** semantische Überschriften, Formulare mit `<label>`, Zeitbalken mit Textalternative (Soll/Ist-Zeiten in der Meta-Zeile).
- **Dunkelmodus:** System folgen, gleiche Tokens.

## 10. Umsetzung

- `tokens.css` mit allen `--bs-*`-Variablen (Hell/Dunkel über `light-dark()` + `color-scheme`).
- Optional Tailwind: Tokens als Theme-Farben abbilden, keine Ad-hoc-Hexwerte im Code.
- Komponenten in React mit gleichen IDs benennen (z. B. `StoryCardDelay` = DS-C12).
- **PDF (Typst):** gleiche Farben und Schriften, Barlow einbetten.
