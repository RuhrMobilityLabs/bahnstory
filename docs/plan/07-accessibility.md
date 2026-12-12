# 07 – Accessibility

Target: **WCAG 2.2 level AA**, also because German BFSG/EN 301 549 expectations are rising
for public-facing services.

## Plan

| Area | Measure | WCAG |
|---|---|---|
| Structure | Landmarks (`header`, `nav`, `main`, `footer`), one `h1` per page, logical heading order, skip link "Zum Inhalt" | 1.3.1, 2.4.1, 2.4.6 |
| Page changes (SPA) | Document title per route, focus moved to the page `h1` after navigation | 2.4.2, 2.4.3 |
| Forms | Visible `<label>` for every field, hints via `aria-describedby`, errors inline with `aria-invalid` + text, focus to the first invalid field, `autocomplete="off"` only for place fields | 1.3.1, 3.3.1, 3.3.2 |
| Choice chips / segments | Native `<input type="checkbox">`/`radio` inside `<fieldset><legend>` – keyboard and screen readers work natively | 1.3.1, 4.1.2 |
| Autocomplete | ARIA 1.2 combobox pattern (`role="combobox"`, `aria-expanded`, `aria-controls`, `aria-activedescendant`), ↑/↓/Enter/Esc, free text always allowed | 4.1.2, 2.1.1 |
| Steps | Step indicator as ordered list with `aria-current="step"`; step heading receives focus on change | 1.3.1, 2.4.3 |
| Live values | Summary bar is a `role="status"`-free region; result text announced only on explicit actions (submit, errors) to avoid chatter | 4.1.3 |
| Status messages | Save/delete/captcha state in `role="status"` / `aria-live="polite"` | 4.1.3 |
| Colour | Text contrast ≥ 4.5:1, large figures/graphics ≥ 3:1; signal orange as text only in `#C63A05` (light) / `#FF8A5C` (dark); colour never the only carrier (bars have text, chips have labels) | 1.4.1, 1.4.3, 1.4.11 |
| Focus | 3 px indigo outline with 2 px offset, never removed; sticky header/summary do not hide focused fields (`scroll-padding`) | 2.4.7, 2.4.11 |
| Targets | ≥ 44 × 44 px for all controls | 2.5.8 (AAA 2.5.5 met) |
| Zoom / reflow | Works at 320 px and 200 % zoom, no horizontal scrolling, inputs 16 px (no iOS zoom) | 1.4.4, 1.4.10 |
| Motion | Transitions ≤ 200 ms, none with `prefers-reduced-motion` | 2.3.3 |
| Captcha | No cognitive test: proof-of-work is invisible | 3.3.8 |
| Language | `<html lang="de">` | 3.1.1 |
| Graphics | Plan/reality bars are `aria-hidden`; the same information is given as text next to them | 1.1.1 |
| Dragging / gestures | None required | 2.5.7 |
| Time limits | Captcha expires after 10 min, renewed automatically and silently | 2.2.1 |

## Checklist for changes

- [ ] Keyboard only: every action reachable, visible focus, logical order.
- [ ] Screen reader (NVDA/VoiceOver/TalkBack): labels, errors and status messages are read.
- [ ] 320 px width and 200 % zoom without horizontal scroll.
- [ ] Light and dark mode contrast checked.
- [ ] `prefers-reduced-motion` respected.
