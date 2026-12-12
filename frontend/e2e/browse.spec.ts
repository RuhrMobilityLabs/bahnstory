// Home without the full list (V1), story list with search, filters and paging, statistics
// with filters and the PDF download (V2, V3, V5).
import { expect, test } from "@playwright/test";
import { expectHeadingFocused, isoDaysAgo, seed, uniquePlace, useGerman } from "./helpers";

test("home shows only the newest stories and leads to list and stats", async ({ page, request }) => {
  await useGerman(page);
  const place = uniquePlace("Startdorf");
  for (let i = 0; i < 6; i++) await seed(request, { origin: place, destination: "Bonn Hbf" });
  await page.goto("/");
  const latest = page.getByRole("region", { name: "Neueste Storys" });
  await expect(latest.locator(".story-list > li")).toHaveCount(5);
  await expect(page.getByRole("link", { name: /Alle \d+ Storys ansehen/ })).toBeVisible();

  // search from the home page
  await page.getByRole("searchbox", { name: "Storys durchsuchen" }).fill(place);
  await page.getByRole("button", { name: "Suchen" }).click();
  await expect(page).toHaveURL(/\/storys\?q=/);
  await expect(page.getByRole("status").filter({ hasText: "gefunden" })).toHaveText("6 Storys gefunden");
  await expectHeadingFocused(page);

  await page.goto("/");
  await page.getByRole("link", { name: "Statistik & PDF-Bericht" }).click();
  await expect(page).toHaveURL(/\/statistik$/);
  await expectHeadingFocused(page);
});

test("list filters by place, line and date and pages with 'Mehr laden'", async ({ page, request }) => {
  await useGerman(page);
  const place = uniquePlace("Filterstadt");
  for (let i = 0; i < 21; i++) {
    await seed(request, { origin: place, destination: "Köln Hbf", line: i === 0 ? "S 12" : "RE 5", date: isoDaysAgo(i === 1 ? 40 : 2) });
  }
  // "Filterstadt Hbf" and "Filterstadt" count together (place key)
  await page.goto(`/storys?place=${encodeURIComponent(place + " Hbf")}`);
  const count = page.getByRole("status").filter({ hasText: "gefunden" });
  await expect(count).toHaveText("21 Storys gefunden");
  await expect(page.locator(".story-list > li")).toHaveCount(20);
  await page.getByRole("button", { name: "Mehr laden" }).click();
  await expect(page.locator(".story-list > li")).toHaveCount(21);

  // line filter via the form ("S12" = "S 12")
  await page.fill("#lf-line", "s12");
  await expect(count).toHaveText("1 Story gefunden");
  await expect(page).toHaveURL(/line=s12/);
  await page.getByRole("button", { name: "Filter zurücksetzen" }).click();
  await expect(page).not.toHaveURL(/place=/);

  // date range
  await page.goto(`/storys?place=${encodeURIComponent(place)}&from=${isoDaysAgo(10)}`);
  await expect(count).toHaveText("20 Storys gefunden");
});

test("statistics with filters and PDF report", async ({ page, request }) => {
  await useGerman(page);
  const place = uniquePlace("Statistikheim");
  await seed(request, { origin: place, destination: "Bonn Hbf", delayTo: "09:06" });
  await seed(request, { origin: place, destination: "Bonn Hbf", delayTo: "08:30" });
  await seed(request, { kind: "positive", origin: place, destination: "Bonn Hbf" });
  await page.goto(`/statistik?place=${encodeURIComponent(place)}`);
  const figures = page.getByRole("region", { name: "Kennzahlen" });
  await expect(figures.getByText("Probleme").locator("..")).toContainText("2");
  await expect(figures.getByText("Lichtblicke").locator("..")).toContainText("1");
  await expect(figures.getByText("Ø Verspätung").locator("..")).toContainText("28 min");
  await expect(page.getByRole("table").first()).toBeVisible();

  const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("link", { name: "PDF-Bericht herunterladen" }).click()]);
  expect(download.suggestedFilename()).toMatch(/^bahnstory-bericht-\d{4}-\d{2}-\d{2}\.pdf$/);
  const stream = await download.createReadStream();
  const head = await new Promise<string>((ok) => stream.once("data", (chunk) => ok(chunk.toString("latin1", 0, 5))));
  expect(head).toBe("%PDF-");
});
