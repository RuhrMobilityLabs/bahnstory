// Flagging, moderation UI (V9) and the language switch (V11).
import { expect, test } from "@playwright/test";
import { ADMIN_TOKEN, seed, uniquePlace, useGerman } from "./helpers";

test("flag a story, hide and unhide it in the moderation UI", async ({ page, request, browser }) => {
  const origin = uniquePlace("Flaggenau");
  const { id } = await seed(request, { kind: "positive", origin, destination: "Bonn Hbf", comment: "Alles bestens." });

  // A visitor flags the story (proof of work runs in the browser).
  const visitor = await browser.newContext({ locale: "de-DE" });
  const v = await visitor.newPage();
  await useGerman(v);
  await v.goto(`/story/${id}`);
  await v.getByRole("button", { name: "Story beanstanden" }).click();
  await v.getByLabel("Spam / Werbung").check({ force: true });
  await v.getByRole("button", { name: "Hinweis absenden" }).click();
  await expect(v.getByText("Danke für deinen Hinweis.")).toBeVisible();
  await visitor.close();

  // Operator: wrong token, then the right one
  await useGerman(page);
  await page.goto("/admin");
  await expect(page.locator('meta[name="robots"]')).toHaveAttribute("content", /noindex/);
  await page.fill("#admin-token", "wrong-token-wrong-token-wrong-token");
  await page.getByRole("button", { name: "Anmelden" }).click();
  await expect(page.getByText("Token ungültig.")).toBeVisible();
  await page.fill("#admin-token", ADMIN_TOKEN);
  await page.getByRole("button", { name: "Anmelden" }).click();

  const item = page.getByRole("article", { name: new RegExp(origin) });
  await expect(item).toContainText("1 Beanstandung");
  await expect(item).toContainText("Spam / Werbung");
  await item.getByRole("button", { name: "Ausblenden" }).click();
  await expect(item).toHaveCount(0);
  expect((await request.get(`/api/stories/${id}`)).status()).toBe(404);

  await page.getByRole("button", { name: "Ausgeblendet" }).click();
  const hidden = page.getByRole("article", { name: new RegExp(origin) });
  await hidden.getByRole("button", { name: "Wieder einblenden" }).click();
  await expect(hidden).toHaveCount(0);
  expect((await request.get(`/api/stories/${id}`)).status()).toBe(200);
});

test("language switch to English and back", async ({ page }) => {
  await useGerman(page);
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("lang", "de");
  await page.getByRole("button", { name: /English/ }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("That’s not how it was planned.");
  await page.reload();
  await expect(page.getByRole("link", { name: "Report a problem" }).first()).toBeVisible();
  await page.goto("/datenschutz");
  await expect(page.getByText("This page is only available in German")).toBeVisible();
  await page.getByRole("button", { name: /Deutsch/ }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "de");
});
