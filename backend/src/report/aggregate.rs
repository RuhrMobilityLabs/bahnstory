//! Statistics over the visible stories matching a filter (V3, V4, P3–P7).
//! Definitions: docs/plan/10-v2-features.md ("V3/V4 Statistics").

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;
use sqlx::{QueryBuilder, Sqlite, SqlitePool};
use time::OffsetDateTime;

use crate::{
    filter::Filter,
    model::{Details, LegMode},
    text,
};

const TOP_PLACES: usize = 25;
const TOP_LINES: usize = 15;
const MONTHS: usize = 24;

#[derive(Debug, Clone, Serialize)]
pub struct Aggregate {
    pub problems: i64,
    pub positives: i64,
    pub delay: DelayStats,
    /// Problem stories with a cancellation or rail replacement (see `is_cancellation`).
    pub cancelled: i64,
    pub costs: CostStats,
    pub refunds: Vec<Count>,
    /// Door-to-door (detail times, otherwise the main connection).
    pub door: Comparison,
    /// Pure ride time (stories with legs only).
    pub ride: Comparison,
    /// Waiting/transfer time (stories with 2+ legs only).
    pub wait: Comparison,
    pub reasons: Vec<Count>,
    pub alternatives: Vec<Count>,
    pub tags: Vec<Count>,
    /// Last 24 months up to the end of the period, oldest first.
    pub months: Vec<MonthStats>,
    pub places: Vec<GroupStats>,
    pub lines_by_delay: Vec<GroupStats>,
    pub lines_by_cancellation: Vec<GroupStats>,
    pub places_by_cancellation: Vec<GroupStats>,
    /// Minimum mentions for `lines_by_delay` (P6.1).
    pub line_min_mentions: i64,
    pub records: Records,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DelayStats {
    /// Problem stories with an actual arrival.
    pub stories: i64,
    pub total_minutes: i64,
    pub avg_minutes: Option<f64>,
    pub median_minutes: Option<f64>,
    pub max_minutes: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CostStats {
    /// Sum of "more" amounts minus sum of "less" amounts.
    pub balance_cents: i64,
    /// Sum of "more" amounts.
    pub extra_cents: i64,
    pub refunded_cents: i64,
    pub claimed_cents: i64,
    pub not_refunded_cents: i64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Comparison {
    pub stories: i64,
    pub avg_planned: Option<f64>,
    pub avg_actual: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Count {
    pub key: String,
    pub count: i64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct MonthStats {
    /// `YYYY-MM`
    pub month: String,
    pub stories: i64,
    pub total_delay: i64,
    pub avg_delay: Option<f64>,
    pub cancelled: i64,
    pub extra_cents: i64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GroupStats {
    pub name: String,
    pub stories: i64,
    pub total_delay: i64,
    pub avg_delay: Option<f64>,
    pub cancelled: i64,
    pub replaced: i64,
    pub extra_cents: i64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Records {
    /// `YYYY-MM` of the current month.
    pub month: String,
    pub biggest_delay: Option<RecordStory>,
    pub top_place: Option<RecordPlace>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecordStory {
    pub id: String,
    pub origin: String,
    pub destination: String,
    pub line: Option<String>,
    pub delay_minutes: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecordPlace {
    pub name: String,
    pub delay_minutes: i64,
    pub stories: i64,
}

#[derive(Debug, sqlx::FromRow)]
struct Row {
    id: String,
    kind: String,
    travel_date: String,
    origin: String,
    destination: String,
    line: Option<String>,
    details: Option<String>,
    planned_minutes: Option<i64>,
    actual_minutes: Option<i64>,
    delay_minutes: Option<i64>,
    door_planned_minutes: Option<i64>,
    door_actual_minutes: Option<i64>,
    ride_planned_minutes: Option<i64>,
    ride_actual_minutes: Option<i64>,
    wait_planned_minutes: Option<i64>,
    wait_actual_minutes: Option<i64>,
    reasons: String,
    alternatives: String,
    cost_effect: Option<String>,
    cost_amount_cents: Option<i64>,
    refund: Option<String>,
    tags: String,
}

/// One story, prepared for aggregation.
struct Item {
    row: Row,
    reasons: Vec<String>,
    alternatives: Vec<String>,
    tags: Vec<String>,
    details: Option<Details>,
    /// Delay with early arrivals counted as 0.
    delay: Option<i64>,
    cancelled: bool,
    replaced: bool,
    extra_cents: i64,
}

impl Item {
    fn new(row: Row) -> Self {
        let list = |json: &str| serde_json::from_str::<Vec<String>>(json).unwrap_or_default();
        let reasons = list(&row.reasons);
        let alternatives = list(&row.alternatives);
        let tags = list(&row.tags);
        let details: Option<Details> = row.details.as_deref().and_then(|d| serde_json::from_str(d).ok());
        let planned_status = |s: &str| {
            details.as_ref().is_some_and(|d| d.planned.legs.iter().any(|l| l.status.as_deref() == Some(s)))
        };
        let replaced = alternatives.iter().any(|a| a == "rail_replacement")
            || planned_status("replaced")
            || details.as_ref().is_some_and(|d| d.actual.legs.iter().any(|l| l.mode == "rail_replacement"));
        let cancelled = reasons.iter().any(|r| r == "cancelled" || r == "partial_cancellation")
            || planned_status("cancelled")
            || replaced;
        let extra_cents = match row.cost_effect.as_deref() {
            Some("more") => row.cost_amount_cents.unwrap_or(0),
            _ => 0,
        };
        Item {
            delay: row.delay_minutes.map(|d| d.max(0)),
            reasons,
            alternatives,
            tags,
            details,
            cancelled,
            replaced,
            extra_cents,
            row,
        }
    }

    fn is_problem(&self) -> bool {
        self.row.kind == "problem"
    }

    /// Lines of the story with per-line cancellation flags and whether the story's delay
    /// is attributed to them (P6). With leg statuses, only the problem legs get the delay.
    fn lines(&self) -> Vec<LineEntry> {
        let mut out: Vec<LineEntry> = Vec::new();
        let mut push = |name: &str, cancelled: bool, replaced: bool, delayed: bool| {
            let key = text::line_key(name);
            if key.is_empty() {
                return;
            }
            if let Some(existing) = out.iter_mut().find(|e| e.key == key) {
                existing.cancelled |= cancelled;
                existing.replaced |= replaced;
                existing.delayed |= delayed;
            } else {
                out.push(LineEntry { key, name: name.trim().to_owned(), cancelled, replaced, delayed });
            }
        };
        let legs: Vec<_> = self
            .details
            .iter()
            .flat_map(|d| &d.planned.legs)
            .filter(|l| LegMode::parse(&l.mode).is_some_and(LegMode::is_transit))
            .filter(|l| l.line.is_some())
            .collect();
        let has_status = legs.iter().any(|l| l.status.is_some());
        if has_status {
            let any_problem = legs.iter().any(|l| matches!(l.status.as_deref(), Some("delayed" | "cancelled" | "replaced")));
            for leg in legs {
                let status = leg.status.as_deref();
                let problem = matches!(status, Some("delayed" | "cancelled" | "replaced"));
                push(
                    leg.line.as_deref().unwrap_or_default(),
                    status == Some("cancelled") || status == Some("replaced"),
                    status == Some("replaced"),
                    problem || !any_problem,
                );
            }
        } else {
            if let Some(line) = &self.row.line {
                push(line, self.cancelled, self.replaced, true);
            }
            for leg in legs {
                push(leg.line.as_deref().unwrap_or_default(), self.cancelled, self.replaced, true);
            }
        }
        out
    }
}

struct LineEntry {
    key: String,
    name: String,
    cancelled: bool,
    replaced: bool,
    delayed: bool,
}

/// Accumulator for a group (place, line, month).
#[derive(Default)]
struct Acc {
    names: HashMap<String, i64>,
    stories: i64,
    delays: Vec<i64>,
    cancelled: i64,
    replaced: i64,
    extra_cents: i64,
}

impl Acc {
    fn add_name(&mut self, name: &str) {
        *self.names.entry(name.to_owned()).or_default() += 1;
    }

    fn finish(self, fallback: &str) -> GroupStats {
        // Most frequent spelling, ties broken alphabetically for stable output.
        let name = self
            .names
            .into_iter()
            .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
            .map(|(n, _)| n)
            .unwrap_or_else(|| fallback.to_owned());
        GroupStats {
            name,
            stories: self.stories,
            total_delay: self.delays.iter().sum(),
            avg_delay: mean(&self.delays),
            cancelled: self.cancelled,
            replaced: self.replaced,
            extra_cents: self.extra_cents,
        }
    }
}

fn mean(values: &[i64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<i64>() as f64 / values.len() as f64)
}

fn median(values: &mut [i64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_unstable();
    let mid = values.len() / 2;
    Some(if values.len().is_multiple_of(2) { (values[mid - 1] + values[mid]) as f64 / 2.0 } else { values[mid] as f64 })
}

fn counts(items: impl Iterator<Item = String>) -> Vec<Count> {
    let mut map: HashMap<String, i64> = HashMap::new();
    for key in items {
        *map.entry(key).or_default() += 1;
    }
    let mut out: Vec<Count> = map.into_iter().map(|(key, count)| Count { key, count }).collect();
    out.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.key.cmp(&b.key)));
    out
}

fn comparison(pairs: impl Iterator<Item = (i64, i64)>) -> Comparison {
    let (planned, actual): (Vec<i64>, Vec<i64>) = pairs.unzip();
    Comparison { stories: planned.len() as i64, avg_planned: mean(&planned), avg_actual: mean(&actual) }
}

/// Minimum number of mentions for the line ranking by average delay (P6.1).
pub fn line_min_mentions(problem_stories: i64) -> i64 {
    match problem_stories {
        n if n >= 200 => 5,
        n if n >= 50 => 3,
        _ => 1,
    }
}

pub async fn compute(pool: &SqlitePool, filter: &Filter) -> sqlx::Result<Aggregate> {
    let mut sql = QueryBuilder::<Sqlite>::new(
        "SELECT id, kind, travel_date, origin, destination, line, details, planned_minutes, actual_minutes,
            delay_minutes, door_planned_minutes, door_actual_minutes, ride_planned_minutes, ride_actual_minutes,
            wait_planned_minutes, wait_actual_minutes, reasons, alternatives, cost_effect, cost_amount_cents,
            refund, tags
         FROM stories WHERE hidden = 0",
    );
    filter.push_sql(&mut sql);
    let rows: Vec<Row> = sql.build_query_as().fetch_all(pool).await?;
    let today = OffsetDateTime::now_utc().date();
    let current_month = format!("{:04}-{:02}", today.year(), u8::from(today.month()));
    Ok(aggregate(rows.into_iter().map(Item::new).collect(), filter, &current_month))
}

fn aggregate(items: Vec<Item>, filter: &Filter, current_month: &str) -> Aggregate {
    let (problems, positives): (Vec<&Item>, Vec<&Item>) = items.iter().partition(|i| i.is_problem());

    let mut delays: Vec<i64> = problems.iter().filter_map(|i| i.delay).collect();
    let delay = DelayStats {
        stories: delays.len() as i64,
        total_minutes: delays.iter().sum(),
        avg_minutes: mean(&delays),
        max_minutes: delays.iter().copied().max(),
        median_minutes: median(&mut delays),
    };

    let mut costs = CostStats::default();
    for item in &problems {
        let amount = item.row.cost_amount_cents.unwrap_or(0);
        match item.row.cost_effect.as_deref() {
            Some("more") => {
                costs.extra_cents += amount;
                costs.balance_cents += amount;
                match item.row.refund.as_deref() {
                    Some("refunded") => costs.refunded_cents += amount,
                    Some("claimed") => costs.claimed_cents += amount,
                    _ => costs.not_refunded_cents += amount,
                }
            }
            Some("less") => costs.balance_cents -= amount,
            _ => {}
        }
    }

    let door = comparison(problems.iter().filter_map(|i| {
        let planned = i.row.door_planned_minutes.or(i.row.planned_minutes)?;
        let actual = i.row.door_actual_minutes.or(if i.row.door_planned_minutes.is_some() { None } else { i.row.actual_minutes })?;
        Some((planned, actual))
    }));
    let ride = comparison(problems.iter().filter_map(|i| Some((i.row.ride_planned_minutes?, i.row.ride_actual_minutes?))));
    let wait = comparison(problems.iter().filter_map(|i| Some((i.row.wait_planned_minutes?, i.row.wait_actual_minutes?))));

    // Months: the 24 months up to the end of the period (or the current month).
    let last_month = filter
        .to
        .as_deref()
        .map(|t| t[..7].to_owned())
        .filter(|m| m.as_str() < current_month)
        .unwrap_or_else(|| current_month.to_owned());
    let mut month_acc: BTreeMap<String, Acc> = month_range(&last_month, MONTHS).into_iter().map(|m| (m, Acc::default())).collect();
    let mut place_acc: HashMap<String, Acc> = HashMap::new();
    let mut place_cancel_acc: HashMap<String, Acc> = HashMap::new();
    let mut line_acc: HashMap<String, Acc> = HashMap::new();
    for item in &problems {
        if let Some(acc) = month_acc.get_mut(&item.row.travel_date[..7]) {
            add_story(acc, item, item.delay);
        }
        let origin_key = text::place_key(&item.row.origin);
        let destination_key = text::place_key(&item.row.destination);
        // A story counts once per place, even if origin and destination are the same place.
        let mut ends = vec![(&origin_key, &item.row.origin)];
        if destination_key != origin_key {
            ends.push((&destination_key, &item.row.destination));
        }
        for (key, name) in ends {
            let acc = place_acc.entry(key.clone()).or_default();
            acc.add_name(&text::place_display(name));
            add_story(acc, item, item.delay);
        }
        let acc = place_cancel_acc.entry(origin_key).or_default();
        acc.add_name(&text::place_display(&item.row.origin));
        add_story(acc, item, item.delay);
        for entry in item.lines() {
            let acc = line_acc.entry(entry.key.clone()).or_default();
            acc.add_name(&entry.name);
            acc.stories += 1;
            if entry.delayed
                && let Some(d) = item.delay
            {
                acc.delays.push(d);
            }
            acc.cancelled += i64::from(entry.cancelled);
            acc.replaced += i64::from(entry.replaced);
        }
    }

    // BTreeMap: months in ascending order.
    let months: Vec<MonthStats> = month_acc
        .into_iter()
        .map(|(month, acc)| {
            let g = acc.finish(&month);
            MonthStats {
                month,
                stories: g.stories,
                total_delay: g.total_delay,
                avg_delay: g.avg_delay,
                cancelled: g.cancelled,
                extra_cents: g.extra_cents,
            }
        })
        .collect();

    let mut places: Vec<GroupStats> = place_acc.into_iter().map(|(k, a)| a.finish(&k)).collect();
    places.sort_by(|a, b| b.total_delay.cmp(&a.total_delay).then(b.stories.cmp(&a.stories)).then_with(|| a.name.cmp(&b.name)));
    places.truncate(TOP_PLACES);

    let mut places_by_cancellation: Vec<GroupStats> =
        place_cancel_acc.into_iter().map(|(k, a)| a.finish(&k)).filter(|g| g.cancelled > 0).collect();
    places_by_cancellation.sort_by(|a, b| b.cancelled.cmp(&a.cancelled).then(b.stories.cmp(&a.stories)).then_with(|| a.name.cmp(&b.name)));
    places_by_cancellation.truncate(TOP_LINES);

    let line_min = line_min_mentions(problems.len() as i64);
    let lines: Vec<GroupStats> = line_acc.into_iter().map(|(k, a)| a.finish(&k)).collect();
    let mut lines_by_delay: Vec<GroupStats> =
        lines.iter().filter(|g| g.stories >= line_min && g.avg_delay.is_some()).cloned().collect();
    lines_by_delay.sort_by(|a, b| {
        b.avg_delay.partial_cmp(&a.avg_delay).unwrap_or(std::cmp::Ordering::Equal).then(b.stories.cmp(&a.stories)).then_with(|| a.name.cmp(&b.name))
    });
    lines_by_delay.truncate(TOP_LINES);
    let mut lines_by_cancellation: Vec<GroupStats> = lines.into_iter().filter(|g| g.cancelled > 0).collect();
    lines_by_cancellation.sort_by(|a, b| b.cancelled.cmp(&a.cancelled).then(b.stories.cmp(&a.stories)).then_with(|| a.name.cmp(&b.name)));
    lines_by_cancellation.truncate(TOP_LINES);

    let refunds = counts(problems.iter().filter_map(|i| i.row.refund.clone()));

    Aggregate {
        problems: problems.len() as i64,
        positives: positives.len() as i64,
        cancelled: problems.iter().filter(|i| i.cancelled).count() as i64,
        delay,
        costs,
        refunds,
        door,
        ride,
        wait,
        reasons: counts(problems.iter().flat_map(|i| i.reasons.clone())),
        alternatives: counts(problems.iter().flat_map(|i| i.alternatives.clone())),
        tags: counts(positives.iter().flat_map(|i| i.tags.clone())),
        months,
        places,
        lines_by_delay,
        lines_by_cancellation,
        places_by_cancellation,
        line_min_mentions: line_min,
        records: records(&problems, current_month),
    }
}

fn add_story(acc: &mut Acc, item: &Item, delay: Option<i64>) {
    acc.stories += 1;
    acc.delays.extend(delay);
    acc.cancelled += i64::from(item.cancelled);
    acc.replaced += i64::from(item.replaced);
    acc.extra_cents += item.extra_cents;
}

/// `count` months ending with `last` (`YYYY-MM`), oldest first.
fn month_range(last: &str, count: usize) -> Vec<String> {
    let year: i32 = last[..4].parse().unwrap_or(2000);
    let month: i32 = last[5..7].parse().unwrap_or(1);
    let index = year * 12 + (month - 1);
    (0..count as i32).rev().map(|back| index - back).map(|i| format!("{:04}-{:02}", i / 12, i % 12 + 1)).collect()
}

/// Records of the current month (F6.3).
fn records(problems: &[&Item], month: &str) -> Records {
    let in_month: Vec<&&Item> = problems.iter().filter(|i| i.row.travel_date.starts_with(month)).collect();
    let biggest_delay = in_month
        .iter()
        .filter_map(|i| Some((i, i.delay?)))
        .filter(|(_, d)| *d > 0)
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.row.id.cmp(&a.0.row.id)))
        .map(|(i, d)| RecordStory {
            id: i.row.id.clone(),
            origin: i.row.origin.clone(),
            destination: i.row.destination.clone(),
            line: i.row.line.clone(),
            delay_minutes: d,
        });
    let mut by_place: HashMap<String, Acc> = HashMap::new();
    for item in &in_month {
        let Some(delay) = item.delay else { continue };
        let origin_key = text::place_key(&item.row.origin);
        let destination_key = text::place_key(&item.row.destination);
        let mut ends = vec![(origin_key.clone(), &item.row.origin)];
        if destination_key != origin_key {
            ends.push((destination_key, &item.row.destination));
        }
        for (key, name) in ends {
            let acc = by_place.entry(key.clone()).or_default();
            acc.add_name(&text::place_display(name));
            acc.stories += 1;
            acc.delays.push(delay);
        }
    }
    let top_place = by_place
        .into_iter()
        .map(|(k, a)| a.finish(&k))
        .filter(|g| g.total_delay > 0)
        .max_by(|a, b| a.total_delay.cmp(&b.total_delay).then(a.stories.cmp(&b.stories)).then_with(|| b.name.cmp(&a.name)))
        .map(|g| RecordPlace { name: g.name, delay_minutes: g.total_delay, stories: g.stories });
    Records { month: month.to_owned(), biggest_delay, top_place }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, date: &str, origin: &str, destination: &str, line: Option<&str>, delay: Option<i64>) -> Row {
        Row {
            id: id.into(),
            kind: "problem".into(),
            travel_date: date.into(),
            origin: origin.into(),
            destination: destination.into(),
            line: line.map(Into::into),
            details: None,
            planned_minutes: Some(30),
            actual_minutes: delay.map(|d| 30 + d),
            delay_minutes: delay,
            door_planned_minutes: None,
            door_actual_minutes: None,
            ride_planned_minutes: None,
            ride_actual_minutes: None,
            wait_planned_minutes: None,
            wait_actual_minutes: None,
            reasons: r#"["delay"]"#.into(),
            alternatives: r#"["same_later"]"#.into(),
            cost_effect: Some("unknown".into()),
            cost_amount_cents: None,
            refund: None,
            tags: "[]".into(),
        }
    }

    #[test]
    fn aggregates() {
        let mut a = row("a", "2026-12-01", "Köln Hbf", "Bonn Hbf", Some("RE 5"), Some(40));
        a.cost_effect = Some("more".into());
        a.cost_amount_cents = Some(5000);
        a.refund = Some("refunded".into());
        let mut b = row("b", "2026-12-03", "Köln", "Düsseldorf", Some("re5"), Some(-3));
        b.reasons = r#"["cancelled"]"#.into();
        b.cost_effect = Some("less".into());
        b.cost_amount_cents = Some(500);
        let c = row("c", "2026-11-20", "Bonn", "Siegburg", None, Some(10));
        let mut d = row("d", "2026-12-04", "Aachen", "Köln", Some("RE 1"), None);
        d.alternatives = r#"["none"]"#.into();
        d.details = Some(
            r#"{"planned":{"start":null,"end":null,"legs":[
                {"mode":"regional","line":"RE 1","from":null,"departure":null,"to":null,"arrival":null,"status":"cancelled"},
                {"mode":"bus","line":"SB 60","from":null,"departure":null,"to":null,"arrival":null,"status":"on_time"}]},
               "actual":{"start":null,"end":null,"legs":[]}}"#
                .into(),
        );
        let mut e = row("e", "2026-12-05", "Hamburg", "Lübeck", None, None);
        e.kind = "positive".into();
        e.tags = r#"["friendly_staff"]"#.into();

        let agg = aggregate([a, b, c, d, e].into_iter().map(Item::new).collect(), &Filter::default(), "2026-12");
        assert_eq!((agg.problems, agg.positives), (4, 1));
        assert_eq!(agg.delay.stories, 3);
        assert_eq!(agg.delay.total_minutes, 50, "early arrival counts as 0");
        assert_eq!(agg.delay.median_minutes, Some(10.0));
        assert_eq!(agg.delay.max_minutes, Some(40));
        assert_eq!(agg.cancelled, 2);
        assert_eq!(agg.costs.extra_cents, 5000);
        assert_eq!(agg.costs.balance_cents, 4500);
        assert_eq!(agg.costs.refunded_cents, 5000);
        assert_eq!(agg.door.stories, 3);

        // Köln and Köln Hbf are one place; Köln has three stories.
        let koeln = agg.places.iter().find(|p| p.name == "Köln").unwrap();
        assert_eq!(koeln.stories, 3);
        assert_eq!(koeln.total_delay, 40);

        // RE 5 and re5 are one line; RE 1 is cancelled via the leg status, SB 60 is not.
        let re5 = agg.lines_by_delay.iter().find(|l| l.name == "RE 5").unwrap();
        assert_eq!((re5.stories, re5.avg_delay), (2, Some(20.0)));
        assert_eq!(agg.lines_by_cancellation.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), vec!["RE 5", "RE 1"], "same cancellations: more mentions first");

        assert_eq!(agg.months.len(), 24);
        assert_eq!(agg.months.last().unwrap().month, "2026-12");
        assert_eq!(agg.months.last().unwrap().stories, 3);
        assert_eq!(agg.months[22].stories, 1);

        assert_eq!(agg.records.biggest_delay.as_ref().unwrap().id, "a");
        let top = agg.records.top_place.unwrap();
        assert_eq!((top.name.as_str(), top.delay_minutes), ("Köln", 40));
        assert_eq!(agg.tags[0].key, "friendly_staff");
    }

    #[test]
    fn helpers() {
        assert_eq!(month_range("2026-02", 3), vec!["2025-12", "2026-01", "2026-02"]);
        assert_eq!(line_min_mentions(49), 1);
        assert_eq!(line_min_mentions(50), 3);
        assert_eq!(line_min_mentions(200), 5);
        assert_eq!(median(&mut [3, 1, 2, 10]), Some(2.5));
    }
}
