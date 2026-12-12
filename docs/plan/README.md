# bahnstory – Planning documents

These documents describe *what* bahnstory is and *why* it is built the way it is.
Reference and how-to documentation for the implemented system lives one level up in [`docs/`](../README.md).

| # | Document | Content |
|---|---|---|
| 01 | [Product brief](01-product-brief.md) | Goal, audience, scope, non-goals, deviations from the original plan |
| 02 | [Requirements](02-requirements.md) | Functional requirements with IDs and acceptance criteria |
| 03 | [UX, layout and content](03-ux-and-content.md) | Screens, flows, explanation texts, layout rules |
| 04 | [Data model and API](04-data-model-and-api.md) | Entities, enums, calculations, endpoints |
| 05 | [Architecture](05-architecture.md) | Components, tech stack, deployment topology |
| 06 | [Security and privacy](06-security-and-privacy.md) | Threat model, spam protection (captcha), headers, data minimisation |
| 07 | [Accessibility](07-accessibility.md) | WCAG 2.2 AA plan and checklist |
| 08 | [Decisions](08-decisions.md) | Architecture decision records (ADR) |
| 09 | [Roadmap](09-roadmap.md) | What is in v1, what comes later |

## Sources and priority

1. The project brief given for this implementation (no registration, captcha without
   external service, the data points to capture, React/Rust/Traefik/Docker, no CDNs).
2. The earlier plan in [`original/`](original/) (German: specification, design system,
   tech stack, logo). It is kept unchanged for reference.

Where the two differ, **(1) wins**. Every deviation is listed in
[01 – Deviations](01-product-brief.md#deviations-from-the-original-plan) and, where it is an
architectural choice, as an ADR in [08](08-decisions.md).

## Status

| Area | Status |
|---|---|
| Planning (this folder) | done for v1 |
| Implementation v1 | done – see [roadmap](09-roadmap.md) for what is deferred |
