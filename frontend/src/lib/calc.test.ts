import { describe, expect, it } from "vitest";
import { compute, detailDurations, parseHHMM, type SectionTimes, waits } from "./calc";

// Shared test table – keep in sync with backend/src/calc.rs
// [departure, arrival, actual arrival, planned, delay, actual]
const CASES: [string, string, string, number, number, number][] = [
  ["07:58", "08:20", "09:06", 22, 46, 68],
  ["07:58", "08:20", "08:20", 22, 0, 22],
  ["07:58", "08:20", "08:15", 22, -5, 17],
  ["23:10", "00:40", "01:25", 90, 45, 135],
  ["22:00", "23:30", "00:15", 90, 45, 135],
  ["06:00", "08:00", "05:59", 120, 1319, 1439],
  ["06:00", "08:00", "06:00", 120, -120, 0],
  ["10:00", "11:00", "08:30", 60, 1290, 1350],
];

describe("calc", () => {
  it.each(CASES)("%s → %s, actual %s", (dep, arr, act, planned, delay, actual) => {
    expect(compute(dep, arr, act)).toEqual({ planned, delay, actual });
  });

  it("handles missing values", () => {
    expect(compute("07:00", "08:00", null)).toEqual({ planned: 60, delay: null, actual: null });
    expect(compute("07:00", "07:00", "08:00")).toEqual({ planned: null, delay: null, actual: null });
    expect(compute("", "08:00", "08:00").planned).toBeNull();
  });

  it("parses HH:MM strictly", () => {
    expect(parseHHMM("00:00")).toBe(0);
    expect(parseHHMM("23:59")).toBe(1439);
    for (const bad of ["24:00", "7:58", "07:60", "ab:cd", "", "07:58:00"]) expect(parseHHMM(bad)).toBeNull();
  });
});

const section = (start: string, legs: [string, string, boolean][], end: string): SectionTimes => ({
  start,
  end,
  legs: legs.map(([departure, arrival, walk]) => ({ departure, arrival, walk })),
});
const empty: SectionTimes = { start: "", end: "", legs: [] };

// Shared detail cases – keep in sync with details_table in backend/src/calc.rs
describe("detail durations", () => {
  it("two legs with a transfer, actual start missing", () => {
    const planned = section("07:40", [["07:58", "08:20", false], ["08:30", "08:45", false]], "08:55");
    const actual = section("", [["08:10", "09:06", false], ["09:20", "09:35", false]], "09:45");
    expect(detailDurations(planned, actual, 46)).toEqual({
      door_planned: 75,
      door_actual: 125,
      ride_planned: 37,
      ride_actual: 71,
      wait_planned: 10,
      wait_actual: 14,
    });
  });

  it("across midnight", () => {
    const d = detailDurations(section("23:30", [["23:45", "00:30", false]], "00:40"), section("23:30", [["00:20", "01:10", false]], "01:20"), null);
    expect([d.door_planned, d.door_actual, d.ride_planned, d.ride_actual, d.wait_planned, d.wait_actual]).toEqual([70, 110, 45, 50, null, null]);
  });

  it("only door times: actual follows from the delay", () => {
    const d = detailDurations(section("07:40", [], "08:55"), empty, 46);
    expect([d.door_planned, d.door_actual, d.ride_planned]).toEqual([75, 121, null]);
  });

  it("walking is not ride time; start/end fall back to the legs", () => {
    const d = detailDurations(section("", [["07:40", "07:55", true], ["07:58", "08:20", false]], ""), null, null);
    expect([d.door_planned, d.ride_planned, d.wait_planned, d.door_actual]).toEqual([40, 22, 3, null]);
  });

  it("actual start anchored within ±12 h", () => {
    expect(detailDurations(section("00:10", [], "01:00"), section("23:50", [], "01:30"), null).door_actual).toBe(100);
  });

  it("lists waits with their place", () => {
    const s: SectionTimes = {
      start: "",
      end: "",
      legs: [
        { departure: "08:10", arrival: "09:06", walk: false, from: "Köln Hbf", to: "Bonn Hbf" },
        { departure: "09:20", arrival: "09:35", walk: false, from: "Bonn Hbf", to: "Bonn-Beuel" },
        { departure: "09:35", arrival: "09:50", walk: true, from: "", to: "" },
      ],
    };
    expect(waits(s)).toEqual([{ place: "Bonn Hbf", minutes: 14 }]);
  });
});
