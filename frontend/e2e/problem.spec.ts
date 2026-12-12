// Problem story with details (V6), refund update (V7) and edit link export (V10).
import { expect, test } from "@playwright/test";
import { isoDaysAgo, uniquePlace, useGerman } from "./helpers";

test("problem story with legs, waits, refund and edit link", async ({ page, browser }) => {
  await useGerman(page);
  const origin = uniquePlace("Testhausen");
  await page.goto("/neu/problem");

  // Step 1: what was planned
  await page.fill("#p-origin", origin);
  await page.fill("#p-destination", "Bonn Hbf");
  await page.selectOption("#p-mode", "regional");
  await page.fill("#p-date", isoDaysAgo(1));
  await page.fill("#p-line", "RE 5");
  await page.fill("#p-planned_departure", "07:58");
  await page.fill("#p-planned_arrival", "08:20");
  await page.getByRole("button", { name: "Weiter" }).click();

  // Step 2: what happened, with details
  await expect(page.getByRole("heading", { name: /Wie lief die Fahrt/ })).toBeFocused();
  await page.getByLabel("Verspätung", { exact: true }).check({ force: true });
  await page.getByLabel("Gleiche Verbindung, nur später").check({ force: true });
  await page.fill("#p-actual_arrival", "09:06");

  await page.getByRole("button", { name: /Details hinzufügen/ }).click();
  await page.fill("#d-planned-start", "07:40");
  await page.fill("#d-planned-end", "08:55");
  await page.fill("#d-actual-end", "09:45");

  const planned = page.getByRole("group", { name: "Geplante Verbindungen" });
  await planned.getByRole("button", { name: "Teilstrecke hinzufügen" }).click();
  // The first leg starts with the main connection (comfort prefill, F1.9).
  await expect(page.locator("#d-planned-0-from")).toHaveValue(origin);
  await expect(page.locator("#d-planned-0-departure")).toHaveValue("07:58");
  await expect(page.locator("#d-planned-0-mode")).toBeFocused();
  await page.fill("#d-planned-0-to", "Bonn Hbf");
  await page.fill("#d-planned-0-arrival", "08:20");
  await planned.getByRole("button", { name: "Teilstrecke hinzufügen" }).click();
  // A new leg continues where the previous one ended.
  await expect(page.locator("#d-planned-1-from")).toHaveValue("Bonn Hbf");
  await expect(page.locator("#d-planned-1-departure")).toHaveValue("08:20");
  await page.selectOption("#d-planned-1-mode", "bus");
  await page.fill("#d-planned-1-line", "610");
  await page.fill("#d-planned-1-departure", "08:30");
  await page.fill("#d-planned-1-to", "Poppelsdorf");
  await page.fill("#d-planned-1-arrival", "08:45");
  await page.selectOption("#d-planned-0-status", "delayed");

  await page.getByRole("button", { name: "Geplante Verbindungen übernehmen" }).click();
  await expect(page.locator("#d-actual-1-to")).toHaveValue("Poppelsdorf");
  await page.fill("#d-actual-0-departure", "08:10");
  await page.fill("#d-actual-0-arrival", "09:06");
  await page.fill("#d-actual-1-departure", "09:20");
  await page.fill("#d-actual-1-arrival", "09:35");

  // Live calculation (same table as calc.rs / calc.test.ts, case 1)
  const results = page.getByRole("region", { name: "Berechnet" });
  await expect(results.getByRole("row", { name: /Tür zu Tür/ })).toContainText("1 h 15 min");
  await expect(results.getByRole("row", { name: /Tür zu Tür/ })).toContainText("2 h 5 min");
  await expect(results.getByRole("row", { name: /Fahrzeit/ })).toContainText("37 min");
  await expect(results.getByRole("row", { name: /Fahrzeit/ })).toContainText("1 h 11 min");
  await expect(results).toContainText("14 min in Bonn Hbf");
  await page.getByRole("button", { name: "Weiter" }).click();

  // Step 3: refund and publish
  await page.getByLabel("Beantragt", { exact: true }).check({ force: true });
  await page.getByRole("button", { name: "Story veröffentlichen" }).click();
  await expect(page).toHaveURL(/\/story\/[^/]+$/);
  await expect(page.getByText(/^Veröffentlicht\./)).toBeVisible();
  const id = page.url().split("/story/")[1]!;

  // Detail page: journey as text
  const journey = page.getByRole("region", { name: "Reiseverlauf" });
  await expect(journey).toContainText("2 h 5 min statt 1 h 15 min");
  await expect(journey).toContainText("14 min in Bonn Hbf");
  await expect(journey).toContainText("Bus 610: Bonn Hbf 08:30 → Poppelsdorf 08:45");
  await expect(journey).toContainText("Verspätet");

  // Refund update without a full edit
  await page.selectOption("#refund-status", "refunded");
  await page.getByRole("button", { name: "Speichern" }).click();
  await expect(page.getByText("Erstattung gespeichert.")).toBeVisible();
  const story = await (await page.request.get(`/api/stories/${id}`)).json();
  expect(story.refund).toBe("refunded");
  expect(story.door_actual_minutes).toBe(125);
  expect(story.wait_actual_minutes).toBe(14);

  // Edit link export to "another device"
  await page.getByRole("button", { name: "Auf anderem Gerät bearbeiten" }).click();
  const link = await page.locator("#edit-link-input").inputValue();
  expect(link).toMatch(new RegExp(`/story/${id}/uebernehmen#k=`));
  const other = await browser.newContext({ locale: "de-DE" });
  const page2 = await other.newPage();
  await page2.goto(link);
  await expect(page2).toHaveURL(new RegExp(`/story/${id}$`));
  await expect(page2.getByText(/Bearbeitungslink übernommen/)).toBeVisible();
  await expect(page2.getByRole("link", { name: "Bearbeiten" })).toBeVisible();
  // a forged link is refused
  await page2.goto(`/story/${id}/uebernehmen#k=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA`);
  await expect(page2.getByText("Dieser Bearbeitungslink ist ungültig oder die Story wurde gelöscht.")).toBeVisible();
  // the secret is removed from the address bar either way
  expect(page2.url()).not.toContain("#k=");
  await other.close();
});
