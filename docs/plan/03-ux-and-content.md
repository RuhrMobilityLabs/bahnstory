# 03 – UX, layout and content

UI language: **German**, informal "du", short and active (tone from the original design
system: honest, a little dry humour, never cynical). All UI strings live in
`frontend/src/content/` so a translation is a single place.

## Screens and routes

| Route | Screen | Content |
|---|---|---|
| `/` | Home | Title "Geplant war das anders.", one-sentence explanation, key figures, search, filter pills, story list, "Mehr laden" |
| `/neu` | Choose | Two large cards: "Problem melden" / "Lichtblick teilen" |
| `/neu/problem` | Problem form | 3 steps: **Geplant** · **Passiert** · **Abschluss**, live summary bar |
| `/neu/lichtblick` | Positive form | One page |
| `/story/:id` | Detail | Route, big delay number (or sun), plan-vs-reality bars, chips, comment, edit/delete (own), "Melden" |
| `/story/:id/bearbeiten` | Edit | Same form, pre-filled |
| `/info` | About & help | What bahnstory is, how numbers are calculated, spam protection explained |
| `/datenschutz` | Privacy | Art. 13 GDPR notice |
| `/impressum` | Imprint | Operator details from server config |

## Problem form – steps

1. **Geplant** – Von, Nach, Datum, Verkehrsmittel, Linie (optional), Abfahrt, Ankunft.
   Live: "Geplante Fahrzeit 1 h 22 min".
2. **Passiert** – "Was ist passiert?" (chips, multi) · "Wie bist du weitergekommen?"
   (chips, multi) · "Wann bist du tatsächlich angekommen?" (hidden if "Gar nicht gefahren").
3. **Abschluss** – "Hat dich das mehr gekostet?" (segment: Mehr / Gleich / Weniger / Weiß nicht)
   + amount · Kommentar · summary (plan vs. reality bars) · "Story veröffentlichen".

The summary bar (dark, sticky at the bottom of the form on mobile) shows planned duration,
actual duration and the delay ("+46 min") as soon as they can be computed – the core
"plan vs. reality" idea is visible while typing.

The spam protection challenge is fetched and solved while the user fills in the form, so
publishing is instant. If it is not ready yet, the button shows "Spam-Schutz wird
berechnet …" and continues automatically.

## Explanation texts (where and why)

Short explanations only where a decision is not obvious. One sentence each, as hint text
under the field (`aria-describedby`), never as a tooltip.

| Where | Text | Why |
|---|---|---|
| Home, under title | "Erzähl, wie deine Fahrt mit Bus und Bahn wirklich lief – ohne Anmeldung. Alle Einträge sind öffentlich." | Sets expectation: public, no account |
| Key figures | "Selbst gemeldet, nicht überprüft." | Honest numbers |
| Form top | "Alles, was du hier einträgst, ist öffentlich. Bitte keine Namen oder andere persönliche Daten." | GDPR / third-party data |
| Planned times | "Laut Fahrplan bzw. Ticket. Ankunft nach Mitternacht erkennen wir automatisch." | Midnight rule |
| What happened | "Mehrfachauswahl möglich." | Chips look like single choice otherwise |
| How did you continue | "Alles, was du genutzt hast – z. B. erst SEV, dann zu Fuß." | Multi-select with example |
| Actual arrival | "Wann warst du am Ziel? Bei Ankunft am nächsten Tag einfach die Uhrzeit eintragen." | – |
| Cost | "Im Vergleich zum geplanten Ticket. Beispiel: Taxi statt Zug = mehr, zu Fuß statt Bus = weniger." | Brief explicitly asks for this |
| Spam protection | "Spam-Schutz ohne Rätsel: Dein Gerät rechnet kurz im Hintergrund." | Users do not expect an invisible captcha |
| After publishing | "Veröffentlicht. Auf diesem Gerät kannst du den Eintrag später bearbeiten oder löschen." | Explains token model without jargon |
| Edit/delete hint (other device) | none – the buttons are simply not shown | Avoid confusion |
| Flag dialog | "Melde Einträge mit beleidigenden, rechtswidrigen oder persönlichen Inhalten." | DSA notice |

## Layout

- One column, max 760 px, 16 px page margin, from 320 px width.
- Sticky header (logo + "Neue Story" button ≥ 700 px). On < 700 px a floating "+" button
  bottom right (safe-area aware) – hidden on form pages so it never covers inputs.
- Primary action of each form step is at the bottom, full width on mobile.
- Story cards as "ticket stubs": route and meta left, big delay number right behind a dashed
  tear-off line; positive cards tinted indigo with a sun instead of the number.
- Plan-vs-reality: two horizontal bars ("Plan", "Real") scaled to the longer one, with the
  duration as text on the right (text is the accessible alternative, not colour).
- Colours, type, radii, spacing from the [original design system](original/Bahnstory-Design-System.md):
  ink `#151515`, signal orange `#FF5A1F` (text variant `#C63A05`), indigo `#3A3F9A` for positive,
  sun `#F2B705`; Barlow / Barlow Condensed (self-hosted).
- Dark mode via `prefers-color-scheme`, same tokens.

## States

| State | Pattern |
|---|---|
| Empty list | Centered sentence + matching action ("Noch keine Lichtblicke. Teil den ersten!") |
| Loading | Skeleton cards; status text for screen readers |
| Error loading | Inline notice with "Erneut versuchen" |
| Form error | Message under the field (`aria-invalid`, `aria-describedby`) + summary at the step's button, focus moves to first invalid field |
| Success | Inline status (`role="status"`), no toast |
| Delete | Inline confirm ("Wirklich löschen?" Ja/Abbrechen), no `window.confirm` |
