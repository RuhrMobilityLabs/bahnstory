//! PDF report (V5, original P0–P10) rendered with the embedded Typst compiler.
//!
//! The template `assets/report.typ` reads `data.json`, which is prepared here with all
//! numbers already formatted (German). Fonts and the logo are compiled into the binary;
//! nothing is read from disk or the network at render time.

use std::sync::LazyLock;

use serde::Serialize;
use serde_json::{Value, json};
use sqlx::{QueryBuilder, Sqlite, SqlitePool};
use typst::{
    Library, LibraryExt, World,
    diag::{FileError, FileResult},
    foundations::{Bytes, Datetime},
    syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot},
    text::{Font, FontBook},
    utils::LazyHash,
};

use typst_layout::PagedDocument;

use super::{Aggregate, aggregate::GroupStats, format as f};
use crate::{
    filter::Filter,
    model::{STORY_COLUMNS, Section, Story, StoryRow},
};

const TEMPLATE: &str = include_str!("../../assets/report.typ");
const LOGO: &[u8] = include_bytes!("../../assets/logo.svg");
const FONTS: &[&[u8]] = &[
    include_bytes!("../../assets/fonts/barlow-latin-400-normal.ttf"),
    include_bytes!("../../assets/fonts/barlow-latin-400-italic.ttf"),
    include_bytes!("../../assets/fonts/barlow-latin-600-normal.ttf"),
    include_bytes!("../../assets/fonts/barlow-latin-700-normal.ttf"),
    include_bytes!("../../assets/fonts/barlow-condensed-latin-600-normal.ttf"),
    include_bytes!("../../assets/fonts/barlow-condensed-latin-700-normal.ttf"),
    include_bytes!("../../assets/fonts/barlow-latin-ext-400-normal.ttf"),
    include_bytes!("../../assets/fonts/barlow-latin-ext-400-italic.ttf"),
    include_bytes!("../../assets/fonts/barlow-latin-ext-600-normal.ttf"),
    include_bytes!("../../assets/fonts/barlow-latin-ext-700-normal.ttf"),
    include_bytes!("../../assets/fonts/barlow-condensed-latin-ext-600-normal.ttf"),
    include_bytes!("../../assets/fonts/barlow-condensed-latin-ext-700-normal.ttf"),
];

/// Newest problem stories (full details) and positive stories in the report (P0.2).
pub const MAX_PROBLEMS: i64 = 600;
pub const MAX_POSITIVES: i64 = 300;
/// Text length in the compact format (P9).
const COMPACT_TEXT: usize = 180;

/// One problem story with all its details, formatted for the report (P8).
#[derive(Debug, Clone, Serialize)]
pub struct ProblemEntry {
    pub date: String,
    pub route: String,
    /// Short summary in the header, e.g. `+47 min · SEV`.
    pub tag: String,
    /// Label/value pairs: route and times (left column) ...
    pub times: Vec<(String, String)>,
    /// ... and what happened, costs and refund (right column).
    pub outcome: Vec<(String, String)>,
    /// Planned and actual journey (optional details); empty lists when not given.
    pub planned: Vec<String>,
    pub actual: Vec<String>,
    /// Comment paragraphs (full text).
    pub comment: Vec<String>,
    pub entered: String,
}

/// One entry in the compact two-column format (P9).
#[derive(Debug, Clone, Serialize)]
pub struct CompactEntry {
    pub date: String,
    pub route: String,
    pub tag: String,
    pub text: String,
}

/// Everything the report needs besides the template.
pub struct ReportInput {
    pub aggregate: Aggregate,
    pub filter: Filter,
    pub problems: Vec<ProblemEntry>,
    pub problems_total: i64,
    pub positives: Vec<CompactEntry>,
    pub positives_total: i64,
    /// First and last travel date of the matching stories.
    pub date_range: Option<(String, String)>,
    /// `YYYY-MM-DD`
    pub generated: String,
}

#[derive(sqlx::FromRow)]
struct CompactRow {
    travel_date: String,
    origin: String,
    destination: String,
    tags: String,
    comment: String,
}

/// Load problem stories, positive stories and the date range for the report.
pub async fn load_input(pool: &SqlitePool, filter: &Filter, aggregate: Aggregate, generated: String) -> sqlx::Result<ReportInput> {
    let mut sql = QueryBuilder::<Sqlite>::new(format!("SELECT {STORY_COLUMNS} FROM stories WHERE hidden = 0 AND kind = 'problem'"));
    filter.push_sql(&mut sql);
    sql.push(" ORDER BY travel_date DESC, planned_departure DESC, created_at DESC, id DESC LIMIT ").push_bind(MAX_PROBLEMS);
    let problems: Vec<StoryRow> = sql.build_query_as().fetch_all(pool).await?;
    let mut count = QueryBuilder::<Sqlite>::new("SELECT COUNT(*) FROM stories WHERE hidden = 0 AND kind = 'problem'");
    filter.push_sql(&mut count);
    let problems_total: i64 = count.build_query_scalar().fetch_one(pool).await?;

    let mut sql = QueryBuilder::<Sqlite>::new(
        "SELECT travel_date, origin, destination, tags, comment
         FROM stories WHERE hidden = 0 AND comment <> '' AND kind = 'positive'",
    );
    filter.push_sql(&mut sql);
    sql.push(" ORDER BY created_at DESC, id DESC LIMIT ").push_bind(MAX_POSITIVES);
    let positives: Vec<CompactRow> = sql.build_query_as().fetch_all(pool).await?;
    let mut count = QueryBuilder::<Sqlite>::new("SELECT COUNT(*) FROM stories WHERE hidden = 0 AND comment <> '' AND kind = 'positive'");
    filter.push_sql(&mut count);
    let positives_total: i64 = count.build_query_scalar().fetch_one(pool).await?;

    let mut range = QueryBuilder::<Sqlite>::new("SELECT MIN(travel_date), MAX(travel_date) FROM stories WHERE hidden = 0");
    filter.push_sql(&mut range);
    let (min, max): (Option<String>, Option<String>) = range.build_query_as().fetch_one(pool).await?;
    Ok(ReportInput {
        aggregate,
        filter: filter.clone(),
        problems: problems.into_iter().map(|r| problem_entry(Story::from(r))).collect(),
        problems_total,
        positives: positives.into_iter().map(compact_entry).collect(),
        positives_total,
        date_range: min.zip(max),
        generated,
    })
}

/// Header summary of a problem story: delay (or "nicht gefahren") and cancellation/SEV.
fn problem_tag(delay_minutes: Option<i64>, reasons: &[String], alternatives: &[String]) -> String {
    let mut parts = Vec::new();
    if alternatives.iter().any(|a| a == "none") {
        parts.push("nicht gefahren".to_owned());
    } else if let Some(d) = delay_minutes {
        parts.push(if d > 0 { format!("+{}", f::minutes(d as f64)) } else { "pünktlich".to_owned() });
    }
    if alternatives.iter().any(|a| a == "rail_replacement") {
        parts.push("SEV".into());
    } else if reasons.iter().any(|r| r == "cancelled" || r == "partial_cancellation") {
        parts.push("Ausfall".into());
    }
    parts.join(" · ")
}

/// Positive story in the compact format (P9).
fn compact_entry(row: CompactRow) -> CompactEntry {
    let tags = serde_json::from_str::<Vec<String>>(&row.tags).unwrap_or_default();
    let tag = match tags.first() {
        Some(first) if tags.len() > 1 => format!("{} +{}", tag_label(first), tags.len() - 1),
        Some(first) => tag_label(first).to_owned(),
        None => String::new(),
    };
    CompactEntry {
        date: f::date(&row.travel_date),
        route: format!("{} › {}", row.origin, row.destination),
        tag,
        text: f::shorten(&row.comment, COMPACT_TEXT),
    }
}

/// `planned` / `actual` minutes as `1 h 19 min statt 22 min` (or the one that is known).
fn compare(planned: Option<i64>, actual: Option<i64>, did_not_travel: bool) -> Option<String> {
    let m = |v: i64| f::minutes(v as f64);
    match (planned, actual) {
        (Some(p), Some(a)) if !did_not_travel => Some(format!("{} statt {}", m(a), m(p))),
        (Some(p), _) => Some(format!("{} geplant", m(p))),
        (None, Some(a)) if !did_not_travel => Some(m(a)),
        _ => None,
    }
}

/// One problem story with all details (P8).
fn problem_entry(story: Story) -> ProblemEntry {
    let did_not_travel = story.alternatives.iter().any(|a| a == "none");
    let mut times: Vec<(String, String)> = Vec::new();
    let mut fact = |label: &str, value: String| times.push((label.to_owned(), value));

    let mode = mode_label(&story.mode);
    fact("Verkehrsmittel", story.line.as_deref().map_or_else(|| mode.to_owned(), |line| format!("{mode} · {line}")));
    let planned = match (&story.planned_departure, &story.planned_arrival) {
        (Some(dep), Some(arr)) => Some(format!("ab {dep} – an {arr}")),
        (Some(dep), None) => Some(format!("ab {dep}")),
        (None, Some(arr)) => Some(format!("an {arr}")),
        (None, None) => None,
    };
    if let Some(planned) = planned {
        fact("Geplant", planned);
    }
    if did_not_travel {
        fact("Tatsächlich", "nicht gefahren".into());
    } else if let Some(actual) = &story.actual_arrival {
        let delay = match story.delay_minutes {
            Some(d) if d > 0 => format!(" (+{})", f::minutes(d as f64)),
            Some(_) => " (pünktlich)".into(),
            None => String::new(),
        };
        fact("Tatsächlich", format!("an {actual}{delay}"));
    }
    if let Some(time) = compare(story.planned_minutes, story.actual_minutes, did_not_travel) {
        fact("Reisezeit", time);
    }
    if let Some(time) = compare(story.door_planned_minutes, story.door_actual_minutes, did_not_travel) {
        fact("Tür zu Tür", time);
    }
    if let Some(time) = compare(story.ride_planned_minutes, story.ride_actual_minutes, did_not_travel) {
        fact("Nur Fahrt", time);
    }
    if let Some(time) = compare(story.wait_planned_minutes, story.wait_actual_minutes, did_not_travel) {
        fact("Warten/Umsteigen", time);
    }

    let mut outcome: Vec<(String, String)> = Vec::new();
    let mut fact = |label: &str, value: String| outcome.push((label.to_owned(), value));
    let labels = |keys: &[String], label: fn(&str) -> &str| keys.iter().map(|k| label(k)).collect::<Vec<_>>().join(", ");
    if !story.reasons.is_empty() {
        fact("Was passiert ist", labels(&story.reasons, reason_label));
    }
    if !story.alternatives.is_empty() {
        fact("Wie es weiterging", labels(&story.alternatives, alternative_label));
    }
    let amount = story.cost_amount_cents.map(|c| format!(" ({})", f::money(c))).unwrap_or_default();
    fact(
        "Kosten",
        match story.cost_effect.as_deref() {
            Some("more") => format!("Hat mehr gekostet{amount}"),
            Some("less") => format!("Hat weniger gekostet{amount}"),
            Some("same") => "Keine Mehrkosten".into(),
            _ => "Keine Angabe".into(),
        },
    );
    fact("Erstattung", story.refund.as_deref().map_or("Keine Angabe", refund_label).to_owned());

    let (planned, actual) = match &story.details {
        Some(details) => (journey(&details.planned), if did_not_travel { Vec::new() } else { journey(&details.actual) }),
        None => (Vec::new(), Vec::new()),
    };
    let comment = story.comment.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned).collect();
    let entered = format!(
        "Eingetragen am {}{}",
        f::date(&story.created_at),
        if story.updated_at.is_some() { ", zuletzt bearbeitet" } else { "" }
    );
    ProblemEntry {
        date: f::date(&story.date),
        route: format!("{} › {}", story.origin, story.destination),
        tag: problem_tag(story.delay_minutes, &story.reasons, &story.alternatives),
        times,
        outcome,
        planned,
        actual,
        comment,
        entered,
    }
}

/// Planned or actual journey as lines: start, one line per leg, end (as on the detail page).
fn journey(section: &Section) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(start) = &section.start {
        lines.push(format!("Losgegangen {start}"));
    }
    for leg in &section.legs {
        let mode = leg_mode_label(&leg.mode);
        let name = match leg.line.as_deref() {
            _ if leg.mode == "walk" => "Fußweg".to_owned(),
            // "Bus 610" rather than "Bus Bus 610", "SEV RE 5" rather than "SEV (Ersatzbus) SEV RE 5"
            Some(line) if line.to_lowercase().starts_with(&mode.to_lowercase())
                || (leg.mode == "rail_replacement" && line.to_lowercase().starts_with("sev")) =>
            {
                line.to_owned()
            }
            Some(line) => format!("{mode} {line}"),
            None => mode.to_owned(),
        };
        let end = |place: &Option<String>, time: &Option<String>| {
            [place.as_deref(), time.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(" ")
        };
        let (from, to) = (end(&leg.from, &leg.departure), end(&leg.to, &leg.arrival));
        let route = if from.is_empty() && to.is_empty() {
            String::new()
        } else {
            format!(": {} › {}", if from.is_empty() { "?" } else { &from }, if to.is_empty() { "?" } else { &to })
        };
        let status = leg.status.as_deref().map(|s| format!(" · {}", leg_status_label(s))).unwrap_or_default();
        lines.push(format!("{name}{route}{status}"));
    }
    if let Some(end) = &section.end {
        lines.push(format!("Angekommen {end}"));
    }
    lines
}

fn mode_label(key: &str) -> &str {
    match key {
        "long_distance" => "Fernzug",
        "regional" => "Regionalzug",
        "sbahn" => "S-Bahn",
        "subway" => "U-Bahn",
        "tram" => "Straßenbahn",
        "bus" => "Bus",
        "other" => "Anderes",
        other => other,
    }
}

fn leg_mode_label(key: &str) -> &str {
    match key {
        "rail_replacement" => "SEV (Ersatzbus)",
        "taxi" => "Taxi / Fahrdienst",
        "car" => "Auto",
        "bicycle" => "Fahrrad",
        "e_scooter" => "E-Scooter",
        "walk" => "Zu Fuß",
        other => mode_label(other),
    }
}

fn leg_status_label(key: &str) -> &str {
    match key {
        "on_time" => "Pünktlich",
        "delayed" => "Verspätet",
        "cancelled" => "Fiel aus",
        "replaced" => "Ersetzt (SEV)",
        other => other,
    }
}

fn reason_label(key: &str) -> &str {
    match key {
        "delay" => "Verspätung",
        "cancelled" => "Ausfall",
        "partial_cancellation" => "Teilausfall",
        "missed_connection" => "Anschluss verpasst",
        "overcrowded" => "Zu voll",
        "other" => "Anderes",
        other => other,
    }
}

fn alternative_label(key: &str) -> &str {
    match key {
        "same_later" => "Gleiche Verbindung, später",
        "rail_replacement" => "Schienenersatzverkehr",
        "other_connection" => "Andere Verbindung",
        "taxi" => "Taxi / Fahrdienst",
        "car" => "Auto",
        "bicycle" => "Fahrrad",
        "e_scooter" => "E-Scooter",
        "walk" => "Zu Fuß",
        "other" => "Anderes",
        "none" => "Gar nicht gefahren",
        other => other,
    }
}

fn tag_label(key: &str) -> &str {
    match key {
        "on_time" => "Pünktlich",
        "connection_worked" => "Anschluss hat geklappt",
        "friendly_staff" => "Nettes Personal",
        "helpful_passengers" => "Hilfsbereite Mitreisende",
        "good_information" => "Gute Information",
        "clean_comfortable" => "Sauber & bequem",
        "scenic" => "Schöne Strecke",
        "other" => "Sonstiges",
        other => other,
    }
}

fn refund_label(key: &str) -> &str {
    match key {
        "not_claimed" => "Nicht beantragt",
        "claimed" => "Beantragt",
        "refunded" => "Erstattet",
        "rejected" => "Abgelehnt",
        other => other,
    }
}

/// Prepare `data.json` for the template.
pub fn data(input: &ReportInput) -> Value {
    let a = &input.aggregate;
    let problems = a.problems;
    let filter = &input.filter;
    let period = match (&filter.from, &filter.to, &input.date_range) {
        (Some(from), Some(to), _) => format!("{} – {}", f::date(from), f::date(to)),
        (Some(from), None, _) => format!("ab {}", f::date(from)),
        (None, Some(to), _) => format!("bis {}", f::date(to)),
        (None, None, Some((min, max))) => format!("{} – {}", f::date(min), f::date(max)),
        (None, None, None) => "Keine Storys".into(),
    };
    let mut filters = Vec::new();
    if let Some(place) = &filter.place {
        filters.push(format!("Ort: {place}"));
    }
    if let Some(line) = &filter.line {
        filters.push(format!("Linie: {line}"));
    }

    let refunded_share = if a.costs.extra_cents > 0 { f::percent(a.costs.refunded_cents, a.costs.extra_cents) } else { "–".into() };
    let tiles = json!([
        { "label": "Problem-Storys", "value": f::int(problems) },
        { "label": "Verspätung gesamt", "value": f::minutes(a.delay.total_minutes as f64) },
        { "label": "Mehrkosten", "value": f::money(a.costs.extra_cents) },
        { "label": "Ø Verspätung", "value": f::opt_minutes(a.delay.avg_minutes) },
        { "label": "Mit Ausfall/SEV", "value": f::percent(a.cancelled, problems) },
        { "label": "Mehrkosten erstattet", "value": refunded_share },
    ]);

    let bars = |c: &super::aggregate::Comparison| {
        json!({
            "stories": c.stories,
            "planned": c.avg_planned.unwrap_or(0.0),
            "actual": c.avg_actual.unwrap_or(0.0),
            "planned_label": f::opt_minutes(c.avg_planned),
            "actual_label": f::opt_minutes(c.avg_actual),
            "extra": match (c.avg_planned, c.avg_actual) {
                (Some(p), Some(x)) if p > 0.0 => format!("+{} %", (((x - p) / p) * 100.0).round() as i64),
                _ => "–".into(),
            },
        })
    };

    let mut intro = vec![format!(
        "Dieser Bericht fasst {} Problem-Storys und {} Lichtblicke zusammen, die Reisende auf bahnstory geteilt haben.",
        f::int(problems),
        f::int(a.positives)
    )];
    if problems > 0 {
        intro.push(format!(
            "Zusammen kamen die Reisenden {} später an als geplant, im Schnitt {} pro Fahrt (Median {}). \
             Bei {} der Storys fiel eine Verbindung aus oder wurde durch Busse ersetzt. \
             Für Ersatzverbindungen gaben die Reisenden {} mehr aus, davon wurden {} erstattet.",
            f::minutes(a.delay.total_minutes as f64),
            f::opt_minutes(a.delay.avg_minutes),
            f::opt_minutes(a.delay.median_minutes),
            f::percent(a.cancelled, problems),
            f::money(a.costs.extra_cents),
            f::money(a.costs.refunded_cents),
        ));
    }

    let overview = json!([
        ["Problem-Storys", f::int(problems)],
        ["… davon mit tatsächlicher Ankunft", f::int(a.delay.stories)],
        ["Verspätung gesamt", f::minutes(a.delay.total_minutes as f64)],
        ["Ø Verspätung", f::opt_minutes(a.delay.avg_minutes)],
        ["Median", f::opt_minutes(a.delay.median_minutes)],
        ["Maximum", f::opt_minutes(a.delay.max_minutes.map(|m| m as f64))],
        ["Storys mit Ausfall/SEV", format!("{} ({})", f::int(a.cancelled), f::percent(a.cancelled, problems))],
        ["Mehrkosten gesamt", f::money(a.costs.extra_cents)],
        ["… erstattet", f::money(a.costs.refunded_cents)],
        ["… beantragt", f::money(a.costs.claimed_cents)],
        ["… nicht erstattet", f::money(a.costs.not_refunded_cents)],
        ["Saldo (mehr − weniger)", f::money(a.costs.balance_cents)],
        ["Lichtblicke", f::int(a.positives)],
    ]);

    // Always the full 24 months, so the bar width does not depend on the data.
    let chart: Vec<Value> = a
        .months
        .iter()
        .map(|m| json!({ "label": f::month_short(&m.month), "value": m.total_delay, "stories": m.stories }))
        .collect();
    let month_rows: Vec<Value> = a
        .months
        .iter()
        .rev()
        .filter(|m| m.stories > 0)
        .map(|m| {
            json!([
                f::month(&m.month),
                f::int(m.stories),
                f::minutes(m.total_delay as f64),
                f::opt_minutes(m.avg_delay),
                f::int(m.cancelled),
                f::money(m.extra_cents)
            ])
        })
        .collect();

    let group_rows = |groups: &[GroupStats]| -> Vec<Value> {
        groups
            .iter()
            .map(|g| {
                json!([
                    g.name,
                    f::int(g.stories),
                    f::minutes(g.total_delay as f64),
                    f::opt_minutes(g.avg_delay),
                    f::int(g.cancelled),
                    f::money(g.extra_cents)
                ])
            })
            .collect()
    };
    let lines_delay: Vec<Value> = a
        .lines_by_delay
        .iter()
        .map(|g| json!([g.name, f::int(g.stories), f::opt_minutes(g.avg_delay), f::minutes(g.total_delay as f64)]))
        .collect();
    let lines_cancel: Vec<Value> = a
        .lines_by_cancellation
        .iter()
        .map(|g| {
            json!([
                g.name,
                f::int(g.stories),
                f::int(g.cancelled - g.replaced),
                f::int(g.replaced),
                f::percent(g.cancelled, g.stories),
                f::opt_minutes(g.avg_delay)
            ])
        })
        .collect();
    let places_cancel: Vec<Value> = a
        .places_by_cancellation
        .iter()
        .map(|g| json!([g.name, f::int(g.stories), f::int(g.cancelled), f::int(g.replaced), f::percent(g.cancelled, g.stories)]))
        .collect();

    let shares = |counts: &[super::aggregate::Count], label: fn(&str) -> &str, whole: i64| -> Vec<Value> {
        counts.iter().map(|c| json!([label(&c.key), f::int(c.count), f::percent(c.count, whole)])).collect()
    };

    let note = |shown: usize, total: i64, what: &str| {
        if (shown as i64) < total {
            format!("Gezeigt werden die neuesten {} von {} {what}.", f::int(shown as i64), f::int(total))
        } else {
            String::new()
        }
    };

    json!({
        "title": "bahnstory – Verspätungsbericht",
        "period": period,
        "filters": filters.join(" · "),
        "generated": f::date(&input.generated),
        "empty": problems == 0 && a.positives == 0,
        "tiles": tiles,
        "door": bars(&a.door),
        "ride": bars(&a.ride),
        "wait": bars(&a.wait),
        "intro": intro,
        "overview": overview,
        "reasons": shares(&a.reasons, reason_label, problems),
        "alternatives": shares(&a.alternatives, alternative_label, problems),
        "refunds": shares(&a.refunds, refund_label, problems),
        "months_chart": chart,
        "months_table": month_rows,
        "places": group_rows(&a.places),
        "lines_delay": lines_delay,
        "line_min": a.line_min_mentions,
        "lines_cancel": lines_cancel,
        "places_cancel": places_cancel,
        "positives": {
            "count": f::int(a.positives),
            "tags": shares(&a.tags, tag_label, a.positives),
            "entries": input.positives,
            "note": note(input.positives.len(), input.positives_total, "Lichtblicken mit Text"),
        },
        "problems": {
            "entries": input.problems,
            "note": note(input.problems.len(), input.problems_total, "Problem-Storys"),
        },
    })
}

struct Assets {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
}

static ASSETS: LazyLock<Assets> = LazyLock::new(|| {
    let fonts: Vec<Font> =
        FONTS.iter().filter_map(|data| Font::new(Bytes::new(*data), 0)).collect();
    Assets {
        library: LazyHash::new(Library::default()),
        book: LazyHash::new(FontBook::from_fonts(&fonts)),
        fonts,
    }
});

fn file_id(path: &str) -> FileId {
    RootedPath::new(VirtualRoot::Project, VirtualPath::new(path).expect("valid virtual path")).intern()
}

struct ReportWorld {
    main: Source,
    data: Bytes,
    today: time::Date,
}

impl World for ReportWorld {
    fn library(&self) -> &LazyHash<Library> {
        &ASSETS.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &ASSETS.book
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() { Ok(self.main.clone()) } else { Err(FileError::NotSource) }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        match id.get().vpath().get_without_slash() {
            "data.json" => Ok(self.data.clone()),
            "logo.svg" => Ok(Bytes::new(LOGO)),
            "report.typ" => Ok(Bytes::from_string(self.main.clone())),
            other => Err(FileError::NotFound(other.into())),
        }
    }

    fn font(&self, index: usize) -> Option<Font> {
        ASSETS.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<typst::foundations::Duration>) -> Option<Datetime> {
        Some(Datetime::Date(self.today))
    }
}

/// Render the report. CPU-bound: call from `spawn_blocking`.
pub fn render(input: &ReportInput) -> anyhow::Result<Vec<u8>> {
    let data = serde_json::to_vec(&data(input))?;
    let today = time::OffsetDateTime::now_utc().date();
    let world = ReportWorld { main: Source::new(file_id("report.typ"), TEMPLATE.to_owned()), data: Bytes::new(data), today };
    let document: PagedDocument = typst::compile(&world)
        .output
        .map_err(|errors| anyhow::anyhow!("report template: {}", errors.iter().map(|e| e.message.as_str()).collect::<Vec<_>>().join("; ")))?;
    typst_pdf::pdf(&document, &typst_pdf::PdfOptions::default())
        .map_err(|errors| anyhow::anyhow!("pdf export: {}", errors.iter().map(|e| e.message.as_str()).collect::<Vec<_>>().join("; ")))
}
