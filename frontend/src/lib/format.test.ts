import { afterEach, describe, expect, it } from "vitest";
import { delay, delaySpoken, duration, money, monthName, parseMoney, setFormatLang, travelDate, moneyInput } from "./format";

describe("format", () => {
  afterEach(() => setFormatLang("de"));

  it("durations", () => {
    expect(duration(0)).toBe("0 min");
    expect(duration(45)).toBe("45 min");
    expect(duration(60)).toBe("1 h");
    expect(duration(82)).toBe("1 h 22 min");
  });

  it("delays", () => {
    expect(delay(46)).toBe("+46 min");
    expect(delay(-5)).toBe("−5 min");
    expect(delay(0)).toBe("pünktlich");
    expect(delaySpoken(61)).toBe("1 Stunde 1 Minute verspätet");
  });

  it("dates and money", () => {
    expect(travelDate("2026-12-02")).toBe("Mi., 2. Dez. 2026");
    expect(money(3850).replace(/\s/g, " ")).toBe("38,50 €");
  });

  it("parses money input", () => {
    expect(parseMoney("12,50")).toBe(1250);
    expect(parseMoney("12.5")).toBe(1250);
    expect(parseMoney("1.234,56 €")).toBe(123456);
    expect(parseMoney("")).toBeNull();
    expect(parseMoney("abc")).toBeNull();
    expect(parseMoney("-3")).toBeNull();
    expect(moneyInput(1250)).toBe("12,50");
  });

  it("english", () => {
    setFormatLang("en");
    expect(delay(0)).toBe("on time");
    expect(delaySpoken(61)).toBe("1 hour 1 minute late");
    expect(travelDate("2026-12-02")).toBe("Wed, 2 Dec 2026");
    expect(money(3850)).toBe("€38.50");
    expect(monthName("2026-12")).toBe("December 2026");
    expect(moneyInput(1250)).toBe("12.50");
  });
});
