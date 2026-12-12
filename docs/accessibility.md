# Accessibility

Target WCAG 2.2 AA. Plan and checklist: [plan/07-accessibility.md](plan/07-accessibility.md).

## How it is implemented

| Topic | Implementation |
|---|---|
| Structure | `header`/`main`/`footer`/`nav`, skip link, one `h1` per page, `lang="de"` |
| SPA navigation | `usePage()` sets the document title and focuses the page `h1` after client-side navigation |
| Forms | Visible labels, hints and errors linked via `aria-describedby`, `aria-invalid`, error summary with `role="alert"`, focus moves to the first invalid field; client validation mirrors the server so server errors are mapped to the same fields |
| Multi-select / single-select | Native checkboxes and radios in `fieldset`/`legend`, styled with `:has()`; checkboxes show a check mark (not only colour) |
| Wizard | Step list with `aria-current="step"`; on step change the step heading (with "Schritt n von 3") is focused |
| Combobox | ARIA 1.2 pattern in `PlaceInput.tsx`, arrow keys/Enter/Escape, polite count announcement, free text allowed |
| Cards | Whole card clickable via the title link's `::after`, so there is one link per card with a meaningful name including the delay ("…, 46 Minuten verspätet") |
| Graphics | Duration bars are `aria-hidden`; values are text next to them |
| Status | Save/delete/flag/captcha states via `role="status"`/`aria-live`; inline confirmation instead of `window.confirm` |
| Captcha | Invisible proof of work – no cognitive test (3.3.8) |
| Contrast | Tokens in `styles/tokens.css`; UI boundaries use `--bs-field-border` (≥ 3:1); orange text uses `--bs-signal-text` |
| Focus | 3 px indigo outline, offset 2 px; `scroll-padding` keeps it clear of the sticky header |
| Targets | All controls ≥ 44 × 44 px |
| Motion | Transitions ≤ 200 ms; disabled under `prefers-reduced-motion` |
| Zoom | Works from 320 px width; inputs use 16 px text (no iOS zoom) |

## Testing

- Automated: Playwright E2E tests (`frontend/e2e/`) on 390 px, 320 px and desktop
  viewports, using roles and accessible names. They check focus after client-side
  navigation, keyboard-reachable flows and the language switch (`<html lang>`). No axe
  scan yet.
- v2 additions:
  - The details editor uses one fieldset per leg with a visible legend; removing a leg
    moves focus to "Teilstrecke hinzufügen", adding one to its first field.
  - The journey timeline is decorative (`aria-hidden`); the same information is an
    ordered text list.
  - Wide statistics tables scroll in a focusable, labelled region.
  - The month chart is decorative; a table holds the values.
  - The PDF is tagged and carries title and language.
  - Imprint and privacy keep `lang="de"` in the English UI.
- Manual before releases: keyboard-only walk through all flows, screen reader
  (NVDA/Firefox, VoiceOver/iOS, TalkBack/Android) on the problem wizard, 200 % zoom,
  dark mode.
