//! Travel time calculations (requirement R4). The frontend mirrors this logic in
//! `frontend/src/lib/calc.ts` for the live preview; this module is authoritative.

const DAY: i64 = 24 * 60;
/// Arrivals up to this many minutes before the planned arrival count as "early".
/// Everything else is interpreted as a delay (possibly past midnight).
pub const MAX_EARLY_MINUTES: i64 = 120;

/// Parse `HH:MM` (24 h) into minutes after midnight.
pub fn parse_hhmm(value: &str) -> Option<i64> {
    let (h, m) = value.split_once(':')?;
    if h.len() != 2 || m.len() != 2 || !h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// Planned duration; an arrival "before" the departure means the next day.
/// Returns 0 when departure and arrival are equal (rejected by validation).
pub fn planned_minutes(departure: i64, arrival: i64) -> i64 {
    (arrival - departure).rem_euclid(DAY)
}

/// Delay of the actual arrival relative to the planned arrival, normalised into
/// `[-MAX_EARLY_MINUTES, DAY - MAX_EARLY_MINUTES)`.
pub fn delay_minutes(planned_arrival: i64, actual_arrival: i64) -> i64 {
    let diff = (actual_arrival - planned_arrival).rem_euclid(DAY);
    if diff >= DAY - MAX_EARLY_MINUTES { diff - DAY } else { diff }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Durations {
    pub planned: i64,
    pub actual: Option<i64>,
    pub delay: Option<i64>,
}

pub fn compute(departure: i64, arrival: i64, actual_arrival: Option<i64>) -> Durations {
    let planned = planned_minutes(departure, arrival);
    let delay = actual_arrival.map(|actual| delay_minutes(arrival, actual));
    Durations { planned, delay, actual: delay.map(|d| (planned + d).max(0)) }
}

/// Times of one section of the optional details (minutes after midnight, unrolled later).
#[derive(Debug, Clone, Default)]
pub struct SectionTimes {
    pub start: Option<i64>,
    pub end: Option<i64>,
    pub legs: Vec<LegTimes>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LegTimes {
    pub departure: Option<i64>,
    pub arrival: Option<i64>,
    /// Walking legs do not count as ride time.
    pub walk: bool,
}

/// Durations derived from the optional details (F3.1–F3.3). All in minutes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DetailDurations {
    pub door_planned: Option<i64>,
    pub door_actual: Option<i64>,
    pub ride_planned: Option<i64>,
    pub ride_actual: Option<i64>,
    pub wait_planned: Option<i64>,
    pub wait_actual: Option<i64>,
}

/// A section with absolute (unrolled) times.
#[derive(Debug, Clone, Default)]
struct Unrolled {
    start: Option<i64>,
    end: Option<i64>,
    legs: Vec<(Option<i64>, Option<i64>, bool)>,
}

impl Unrolled {
    fn first(&self) -> Option<i64> {
        self.start.or_else(|| self.legs.first().and_then(|l| l.0))
    }

    fn last(&self) -> Option<i64> {
        self.end.or_else(|| self.legs.last().and_then(|l| l.1))
    }

    fn ride(&self) -> Option<i64> {
        let rides: Vec<i64> = self
            .legs
            .iter()
            .filter(|(_, _, walk)| !walk)
            .filter_map(|&(dep, arr, _)| Some(arr? - dep?))
            .collect();
        (!rides.is_empty()).then(|| rides.iter().sum())
    }

    fn wait(&self) -> Option<i64> {
        let waits: Vec<i64> = self.legs.windows(2).filter_map(|w| Some(w[1].0? - w[0].1?)).collect();
        (!waits.is_empty()).then(|| waits.iter().sum())
    }
}

/// Put the times of a section in order: every time is at or after the previous one
/// (an "earlier" time means the next day, F3.7). The first time is placed within ±12 h
/// of `anchor` if given.
fn unroll(section: &SectionTimes, anchor: Option<i64>) -> Unrolled {
    let mut prev: Option<i64> = None;
    let mut place = |value: Option<i64>| -> Option<i64> {
        let t = value?;
        let abs = match (prev, anchor) {
            (Some(p), _) => p + (t - p).rem_euclid(DAY),
            (None, Some(a)) => a + (t - a + DAY / 2).rem_euclid(DAY) - DAY / 2,
            (None, None) => t,
        };
        prev = Some(abs);
        Some(abs)
    };
    let start = place(section.start);
    let legs = section.legs.iter().map(|l| (place(l.departure), place(l.arrival), l.walk)).collect();
    let end = place(section.end);
    Unrolled { start, end, legs }
}

/// Door-to-door, ride and waiting times from the optional details.
///
/// - Door-to-door planned = end − start; missing start/end fall back to the first
///   departure/last arrival of the legs (F3.6).
/// - The actual section is anchored to the planned start; a missing actual start is the
///   planned start. Without any actual end, the arrival delay of the main connection is
///   added to the planned door-to-door time.
/// - `actual` is `None` when the traveller did not travel.
pub fn detail_durations(planned: &SectionTimes, actual: Option<&SectionTimes>, delay: Option<i64>) -> DetailDurations {
    let p = unroll(planned, None);
    let p_first = p.first();
    let door_planned = match (p_first, p.last()) {
        (Some(first), Some(last)) if last > first => Some(last - first),
        _ => None,
    };
    let mut out =
        DetailDurations { door_planned, ride_planned: p.ride(), wait_planned: p.wait(), ..Default::default() };
    let Some(actual) = actual else { return out };
    let a = unroll(actual, p_first);
    let a_start = a.start.or(p_first);
    out.door_actual = match (a_start, a.last()) {
        (Some(start), Some(end)) => Some((end - start).max(0)),
        _ => door_planned.zip(delay).map(|(door, delay)| (door + delay).max(0)),
    };
    out.ride_actual = a.ride();
    out.wait_actual = a.wait();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shared test table – keep in sync with `frontend/src/lib/calc.test.ts`.
    /// (departure, arrival, actual arrival, planned, delay, actual)
    const CASES: &[(&str, &str, &str, i64, i64, i64)] = &[
        ("07:58", "08:20", "09:06", 22, 46, 68),
        ("07:58", "08:20", "08:20", 22, 0, 22),
        ("07:58", "08:20", "08:15", 22, -5, 17),
        ("23:10", "00:40", "01:25", 90, 45, 135),
        ("22:00", "23:30", "00:15", 90, 45, 135),
        ("06:00", "08:00", "05:59", 120, 1319, 1439),
        ("06:00", "08:00", "06:00", 120, -120, 0),
        // 2.5 h "early" is not plausible: interpreted as arriving the next day.
        ("10:00", "11:00", "08:30", 60, 1290, 1350),
    ];

    #[test]
    fn table() {
        for &(dep, arr, act, planned, delay, actual) in CASES {
            let d = compute(parse_hhmm(dep).unwrap(), parse_hhmm(arr).unwrap(), parse_hhmm(act));
            assert_eq!(d, Durations { planned, delay: Some(delay), actual: Some(actual) }, "{dep} {arr} {act}");
        }
    }

    #[test]
    fn without_actual_arrival() {
        assert_eq!(compute(60, 120, None), Durations { planned: 60, delay: None, actual: None });
    }

    #[test]
    fn parse() {
        assert_eq!(parse_hhmm("00:00"), Some(0));
        assert_eq!(parse_hhmm("23:59"), Some(1439));
        for bad in ["24:00", "7:58", "07:5", "07:60", "ab:cd", "", "07-58", "+7:58", "07:58:00"] {
            assert_eq!(parse_hhmm(bad), None, "{bad}");
        }
    }

    fn section(start: &str, legs: &[(&str, &str, bool)], end: &str) -> SectionTimes {
        SectionTimes {
            start: parse_hhmm(start),
            end: parse_hhmm(end),
            legs: legs
                .iter()
                .map(|&(dep, arr, walk)| LegTimes { departure: parse_hhmm(dep), arrival: parse_hhmm(arr), walk })
                .collect(),
        }
    }

    /// Shared detail cases – keep in sync with `frontend/src/lib/calc.test.ts`.
    #[test]
    fn details_table() {
        // Two legs with a transfer, actual start missing (= planned start).
        let planned = section("07:40", &[("07:58", "08:20", false), ("08:30", "08:45", false)], "08:55");
        let actual = section("", &[("08:10", "09:06", false), ("09:20", "09:35", false)], "09:45");
        assert_eq!(
            detail_durations(&planned, Some(&actual), Some(46)),
            DetailDurations {
                door_planned: Some(75),
                door_actual: Some(125),
                ride_planned: Some(37),
                ride_actual: Some(71),
                wait_planned: Some(10),
                wait_actual: Some(14),
            }
        );

        // Across midnight.
        let planned = section("23:30", &[("23:45", "00:30", false)], "00:40");
        let actual = section("23:30", &[("00:20", "01:10", false)], "01:20");
        let d = detail_durations(&planned, Some(&actual), None);
        assert_eq!((d.door_planned, d.door_actual, d.ride_planned, d.ride_actual), (Some(70), Some(110), Some(45), Some(50)));
        assert_eq!((d.wait_planned, d.wait_actual), (None, None));

        // Only door times: actual follows from the arrival delay.
        let planned = section("07:40", &[], "08:55");
        let d = detail_durations(&planned, Some(&SectionTimes::default()), Some(46));
        assert_eq!((d.door_planned, d.door_actual, d.ride_planned), (Some(75), Some(121), None));

        // Walking is not ride time; start/end fall back to the legs.
        let planned = section("", &[("07:40", "07:55", true), ("07:58", "08:20", false)], "");
        let d = detail_durations(&planned, None, None);
        assert_eq!((d.door_planned, d.ride_planned, d.wait_planned, d.door_actual), (Some(40), Some(22), Some(3), None));

        // Actual start before midnight, planned start after: anchored within ±12 h.
        let planned = section("00:10", &[], "01:00");
        let actual = section("23:50", &[], "01:30");
        let d = detail_durations(&planned, Some(&actual), None);
        assert_eq!(d.door_actual, Some(100));
    }
}
