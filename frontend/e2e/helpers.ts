// Helpers for the E2E tests: seeding stories through the API (with a solved captcha).
import { createHash, randomUUID } from "node:crypto";
import type { APIRequestContext, Page } from "@playwright/test";
import { expect } from "@playwright/test";

export const ADMIN_TOKEN = "e2e-admin-token-0123456789-abcdefghijklmnop";

/** Unique, searchable place name per test (the database is shared by all tests). */
export const uniquePlace = (prefix: string) => `${prefix} ${randomUUID().slice(0, 8)}`;

interface Challenge {
  challenge: string;
  salt: string;
  max_number: number;
  signature: string;
}

async function solve(request: APIRequestContext) {
  const c = (await (await request.get("/api/challenge")).json()) as Challenge;
  for (let n = 0; n <= c.max_number; n++) {
    if (createHash("sha256").update(c.salt + n).digest("hex") === c.challenge) {
      return { salt: c.salt, challenge: c.challenge, signature: c.signature, number: n };
    }
  }
  throw new Error("captcha not solvable");
}

export interface SeedStory {
  kind?: "problem" | "positive";
  origin: string;
  destination: string;
  date?: string;
  line?: string;
  delayTo?: string;
  comment?: string;
}

export function isoDaysAgo(days: number) {
  const d = new Date();
  d.setDate(d.getDate() - days);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

/** Create a story through the API; returns its id and edit token. */
export async function seed(request: APIRequestContext, s: SeedStory) {
  const kind = s.kind ?? "problem";
  const story =
    kind === "problem"
      ? {
          kind,
          origin: s.origin,
          destination: s.destination,
          date: s.date ?? isoDaysAgo(1),
          mode: "regional",
          line: s.line ?? "RE 5",
          planned_departure: "07:58",
          planned_arrival: "08:20",
          actual_arrival: s.delayTo ?? "09:06",
          reasons: ["delay"],
          alternatives: ["same_later"],
          cost_effect: "unknown",
          comment: s.comment ?? "",
        }
      : {
          kind,
          origin: s.origin,
          destination: s.destination,
          date: s.date ?? isoDaysAgo(1),
          mode: "tram",
          line: s.line ?? null,
          tags: ["friendly_staff"],
          comment: s.comment ?? "",
        };
  const response = await request.post("/api/stories", { data: { story, captcha: await solve(request), website: "" } });
  expect(response.status(), await response.text()).toBe(201);
  const body = (await response.json()) as { story: { id: string }; edit_token: string };
  return { id: body.story.id, token: body.edit_token };
}

/** The focused element after client-side navigation should be the page heading (WCAG 2.4.3). */
export async function expectHeadingFocused(page: Page) {
  await expect.poll(() => page.evaluate(() => document.activeElement?.tagName)).toBe("H1");
}

/** Pick German explicitly (the browser default may be English). */
export async function useGerman(page: Page) {
  await page.addInitScript(() => {
    if (!localStorage.getItem("bahnstory.lang")) localStorage.setItem("bahnstory.lang", "de");
  });
}
