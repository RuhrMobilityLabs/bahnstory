//! Validation and normalisation of story input (requirements R1, R2).

use time::{Date, Duration, macros::format_description};

use crate::{
    calc,
    error::{ApiError, ApiResult},
    model::{
        Alternative, CostEffect, Details, Kind, Leg, LegMode, LegStatus, Mode, NewStory, Reason, Refund,
        Section, SectionInput, StoryInput, Tag,
    },
    text,
};

pub const MAX_PLACE: usize = 80;
pub const MAX_LINE: usize = 20;
pub const MAX_COMMENT: usize = 2000;
pub const MAX_FLAG_NOTE: usize = 500;
pub const MAX_COST_CENTS: i64 = 999_999;
pub const MAX_LEGS: usize = 8;

/// Validate `input`. `today` is the server's current date (UTC); travel dates up to one
/// day in the future are accepted to tolerate time zones.
pub fn story(input: &StoryInput, today: Date) -> ApiResult<NewStory> {
    let kind = Kind::parse(&input.kind).ok_or_else(|| ApiError::validation("kind", "Unbekannte Art des Eintrags."))?;
    let origin = required_text(&input.origin, "origin", "Bitte gib an, wo die Fahrt begann.")?;
    let destination = required_text(&input.destination, "destination", "Bitte gib das Ziel an.")?;
    let date = date(&input.date, today)?;
    let mode = Mode::parse(&input.mode).ok_or_else(|| ApiError::validation("mode", "Bitte wähle ein Verkehrsmittel."))?;
    let line = optional_text(input.line.as_deref(), MAX_LINE, "line")?;
    let comment = optional_text(input.comment.as_deref(), MAX_COMMENT, "comment")?.unwrap_or_default();

    let mut story = NewStory {
        kind,
        date,
        origin,
        destination,
        mode,
        line,
        planned_departure: None,
        planned_arrival: None,
        actual_arrival: None,
        planned_minutes: None,
        actual_minutes: None,
        delay_minutes: None,
        reasons: Vec::new(),
        alternatives: Vec::new(),
        cost_effect: None,
        cost_amount_cents: None,
        tags: Vec::new(),
        comment,
        details: None,
        extra: calc::DetailDurations::default(),
        refund: None,
    };

    match kind {
        Kind::Problem => problem(input, &mut story)?,
        Kind::Positive => {
            story.tags = enum_list(&input.tags, Tag::parse, "tags", "Unbekannte Auswahl bei „Was war gut?“.")?;
            if story.tags.is_empty() && story.comment.is_empty() {
                return Err(ApiError::validation(
                    "tags",
                    "Bitte wähle mindestens einen Punkt aus oder schreib ein paar Worte.",
                ));
            }
        }
    }
    Ok(story)
}

fn problem(input: &StoryInput, story: &mut NewStory) -> ApiResult<()> {
    let departure = time_field(input.planned_departure.as_deref(), "planned_departure", "Bitte gib die geplante Abfahrt an.")?;
    let arrival = time_field(input.planned_arrival.as_deref(), "planned_arrival", "Bitte gib die geplante Ankunft an.")?;
    let (dep_min, arr_min) = (calc::parse_hhmm(&departure).unwrap_or(0), calc::parse_hhmm(&arrival).unwrap_or(0));
    if dep_min == arr_min {
        return Err(ApiError::validation("planned_arrival", "Abfahrt und Ankunft dürfen nicht gleich sein."));
    }

    story.reasons = enum_list(&input.reasons, Reason::parse, "reasons", "Unbekannte Auswahl bei „Was ist passiert?“.")?;
    if story.reasons.is_empty() {
        return Err(ApiError::validation("reasons", "Bitte wähle aus, was passiert ist."));
    }
    story.alternatives =
        enum_list(&input.alternatives, Alternative::parse, "alternatives", "Unbekannte Auswahl bei „Wie bist du weitergekommen?“.")?;
    if story.alternatives.is_empty() {
        return Err(ApiError::validation("alternatives", "Bitte wähle aus, wie du weitergekommen bist."));
    }
    let did_not_travel = story.alternatives.contains(&Alternative::None);
    if did_not_travel && story.alternatives.len() > 1 {
        return Err(ApiError::validation(
            "alternatives",
            "„Gar nicht gefahren“ lässt sich nicht mit anderen Antworten kombinieren.",
        ));
    }

    let actual = if did_not_travel {
        None
    } else {
        Some(time_field(input.actual_arrival.as_deref(), "actual_arrival", "Bitte gib an, wann du tatsächlich angekommen bist.")?)
    };

    let cost_effect = match input.cost_effect.as_deref().filter(|s| !s.is_empty()) {
        None => CostEffect::Unknown,
        Some(value) => CostEffect::parse(value)
            .ok_or_else(|| ApiError::validation("cost_effect", "Unbekannte Auswahl bei den Kosten."))?,
    };
    let cost_amount_cents = match (cost_effect, input.cost_amount_cents) {
        (_, None) => None,
        (CostEffect::More | CostEffect::Less, Some(cents)) if (0..=MAX_COST_CENTS).contains(&cents) => Some(cents),
        (CostEffect::More | CostEffect::Less, Some(_)) => {
            return Err(ApiError::validation("cost_amount_cents", "Bitte gib einen Betrag zwischen 0 und 9.999,99 € an."));
        }
        (_, Some(_)) => {
            return Err(ApiError::validation(
                "cost_amount_cents",
                "Ein Betrag ist nur bei „Mehr“ oder „Weniger“ möglich.",
            ));
        }
    };

    let durations = calc::compute(dep_min, arr_min, actual.as_deref().and_then(calc::parse_hhmm));
    story.planned_minutes = Some(durations.planned);
    story.delay_minutes = durations.delay;
    story.actual_minutes = durations.actual;
    story.planned_departure = Some(departure);
    story.planned_arrival = Some(arrival);
    story.actual_arrival = actual;
    story.cost_effect = Some(cost_effect);
    story.cost_amount_cents = cost_amount_cents;
    story.refund = refund(input.refund.as_deref())?;

    if let Some(details) = input.details.as_ref() {
        let planned = section(&details.planned, true, "geplant")?;
        let actual = if did_not_travel { Section::default() } else { section(&details.actual, false, "tatsächlich")? };
        if !planned.is_empty() || !actual.is_empty() {
            story.extra = calc::detail_durations(
                &section_times(&planned),
                (!did_not_travel).then(|| section_times(&actual)).as_ref(),
                story.delay_minutes,
            );
            story.details = Some(Details { planned, actual });
        }
    }
    Ok(())
}

pub fn refund(value: Option<&str>) -> ApiResult<Option<Refund>> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) => Refund::parse(v)
            .map(Some)
            .ok_or_else(|| ApiError::validation("refund", "Unbekannte Auswahl bei der Erstattung.")),
    }
}

/// Validate one section of the optional details. `which` names it in error messages.
fn section(input: &SectionInput, planned: bool, which: &str) -> ApiResult<Section> {
    let invalid = |what: String| ApiError::validation("details", format!("Details ({which}): {what}"));
    if input.legs.len() > MAX_LEGS {
        return Err(invalid(format!("höchstens {MAX_LEGS} Teilstrecken.")));
    }
    let time = |value: Option<&str>, what: &str| -> ApiResult<Option<String>> {
        match value.map(str::trim).filter(|v| !v.is_empty()) {
            None => Ok(None),
            Some(v) if calc::parse_hhmm(v).is_some() => Ok(Some(v.to_owned())),
            Some(_) => Err(invalid(format!("{what}: Bitte die Uhrzeit im Format HH:MM angeben."))),
        }
    };
    let mut legs = Vec::with_capacity(input.legs.len());
    for (i, leg) in input.legs.iter().enumerate() {
        let n = i + 1;
        let mode = LegMode::parse(&leg.mode)
            .ok_or_else(|| invalid(format!("Teilstrecke {n}: Bitte wähle ein Verkehrsmittel.")))?;
        let text = |value: Option<&str>, max: usize| -> ApiResult<Option<String>> {
            let cleaned = value.map(|v| text::clean(v, false)).filter(|v| !v.is_empty());
            match cleaned {
                Some(v) if v.chars().count() > max => {
                    Err(invalid(format!("Teilstrecke {n}: Bitte höchstens {max} Zeichen.")))
                }
                other => Ok(other),
            }
        };
        let status = if planned {
            match leg.status.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
                None => None,
                Some(v) => Some(
                    LegStatus::parse(v)
                        .ok_or_else(|| invalid(format!("Teilstrecke {n}: Unbekannter Status.")))?
                        .as_str()
                        .to_owned(),
                ),
            }
        } else {
            None
        };
        legs.push(Leg {
            mode: mode.as_str().to_owned(),
            line: text(leg.line.as_deref(), MAX_LINE)?,
            from: text(leg.from.as_deref(), MAX_PLACE)?,
            departure: time(leg.departure.as_deref(), &format!("Teilstrecke {n}, Abfahrt"))?,
            to: text(leg.to.as_deref(), MAX_PLACE)?,
            arrival: time(leg.arrival.as_deref(), &format!("Teilstrecke {n}, Ankunft"))?,
            status,
        });
    }
    Ok(Section {
        start: time(input.start.as_deref(), "Losgegangen")?,
        end: time(input.end.as_deref(), "Angekommen")?,
        legs,
    })
}

/// Times of a validated section for `calc::detail_durations`.
pub fn section_times(section: &Section) -> calc::SectionTimes {
    let parse = |v: &Option<String>| v.as_deref().and_then(calc::parse_hhmm);
    calc::SectionTimes {
        start: parse(&section.start),
        end: parse(&section.end),
        legs: section
            .legs
            .iter()
            .map(|l| calc::LegTimes {
                departure: parse(&l.departure),
                arrival: parse(&l.arrival),
                walk: l.mode == LegMode::Walk.as_str(),
            })
            .collect(),
    }
}

fn required_text(value: &str, field: &'static str, missing: &str) -> ApiResult<String> {
    let cleaned = text::clean(value, false);
    if cleaned.is_empty() {
        return Err(ApiError::validation(field, missing));
    }
    if cleaned.chars().count() > MAX_PLACE {
        return Err(ApiError::validation(field, format!("Bitte höchstens {MAX_PLACE} Zeichen.")));
    }
    Ok(cleaned)
}

pub fn optional_text(value: Option<&str>, max: usize, field: &'static str) -> ApiResult<Option<String>> {
    let Some(value) = value else { return Ok(None) };
    let cleaned = text::clean(value, max > MAX_LINE);
    if cleaned.chars().count() > max {
        return Err(ApiError::validation(field, format!("Bitte höchstens {max} Zeichen.")));
    }
    Ok((!cleaned.is_empty()).then_some(cleaned))
}

fn time_field(value: Option<&str>, field: &'static str, missing: &str) -> ApiResult<String> {
    let value = value.map(str::trim).unwrap_or_default();
    if value.is_empty() {
        return Err(ApiError::validation(field, missing));
    }
    calc::parse_hhmm(value)
        .map(|_| value.to_owned())
        .ok_or_else(|| ApiError::validation(field, "Bitte die Uhrzeit im Format HH:MM angeben."))
}

fn date(value: &str, today: Date) -> ApiResult<String> {
    let format = format_description!("[year]-[month]-[day]");
    let parsed = Date::parse(value.trim(), &format)
        .map_err(|_| ApiError::validation("date", "Bitte gib ein gültiges Datum an."))?;
    let earliest = Date::from_calendar_date(2000, time::Month::January, 1).expect("valid date");
    if parsed < earliest || parsed > today + Duration::days(1) {
        return Err(ApiError::validation("date", "Das Datum darf nicht in der Zukunft liegen."));
    }
    Ok(parsed.format(&format).expect("formattable date"))
}

/// Parse a list of enum values, removing duplicates while keeping the order.
fn enum_list<T: PartialEq + Copy>(
    values: &[String],
    parse: fn(&str) -> Option<T>,
    field: &'static str,
    unknown: &str,
) -> ApiResult<Vec<T>> {
    if values.len() > 20 {
        return Err(ApiError::validation(field, unknown));
    }
    let mut out = Vec::new();
    for value in values {
        let item = parse(value).ok_or_else(|| ApiError::validation(field, unknown))?;
        if !out.contains(&item) {
            out.push(item);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::date;

    const TODAY: Date = date!(2026 - 12 - 11);

    fn problem_input() -> StoryInput {
        StoryInput {
            kind: "problem".into(),
            date: "2026-12-10".into(),
            origin: " Köln Hbf ".into(),
            destination: "Bonn Hbf".into(),
            mode: "regional".into(),
            line: Some("RE 5".into()),
            planned_departure: Some("07:58".into()),
            planned_arrival: Some("08:20".into()),
            actual_arrival: Some("09:06".into()),
            reasons: vec!["delay".into(), "missed_connection".into(), "delay".into()],
            alternatives: vec!["rail_replacement".into(), "walk".into()],
            cost_effect: Some("more".into()),
            cost_amount_cents: Some(1250),
            tags: vec![],
            comment: Some("  Ersatzbus kam spät.  ".into()),
            details: None,
            refund: Some("claimed".into()),
        }
    }

    fn leg(mode: &str, dep: &str, arr: &str) -> crate::model::LegInput {
        crate::model::LegInput {
            mode: mode.into(),
            line: Some(" RE 5 ".into()),
            from: Some("Köln Hbf".into()),
            departure: Some(dep.into()),
            to: Some("Bonn Hbf".into()),
            arrival: Some(arr.into()),
            status: Some("delayed".into()),
        }
    }

    #[test]
    fn details_are_validated_and_computed() {
        let mut input = problem_input();
        input.details = Some(crate::model::DetailsInput {
            planned: SectionInput { start: Some("07:40".into()), end: Some("08:30".into()), legs: vec![leg("regional", "07:58", "08:20")] },
            actual: SectionInput { start: None, end: Some("09:15".into()), legs: vec![leg("regional", "08:10", "09:06")] },
        });
        let story = story(&input, TODAY).unwrap();
        let details = story.details.unwrap();
        assert_eq!(details.planned.legs[0].line.as_deref(), Some("RE 5"));
        assert_eq!(details.planned.legs[0].status.as_deref(), Some("delayed"));
        assert_eq!(details.actual.legs[0].status, None, "status only for planned legs");
        assert_eq!(story.extra.door_planned, Some(50));
        assert_eq!(story.extra.door_actual, Some(95));
        assert_eq!(story.extra.ride_actual, Some(56));
        assert_eq!(story.refund, Some(Refund::Claimed));

        // empty details are dropped
        input.details = Some(Default::default());
        assert_eq!(super::story(&input, TODAY).unwrap().details, None);

        // did not travel: actual section ignored
        input.alternatives = vec!["none".into()];
        input.actual_arrival = None;
        input.details = Some(crate::model::DetailsInput {
            planned: SectionInput { legs: vec![leg("regional", "07:58", "08:20")], ..Default::default() },
            actual: SectionInput { legs: vec![leg("taxi", "08:10", "09:06")], ..Default::default() },
        });
        let story = super::story(&input, TODAY).unwrap();
        assert!(story.details.unwrap().actual.legs.is_empty());
        assert_eq!(story.extra.door_actual, None);
    }

    #[test]
    fn rejects_bad_details() {
        type Mutation = fn(&mut crate::model::DetailsInput);
        let cases: Vec<Mutation> = vec![
            |d| d.planned.legs[0].mode = "zeppelin".into(),
            |d| d.planned.legs[0].departure = Some("7:58".into()),
            |d| d.planned.legs[0].status = Some("late".into()),
            |d| d.planned.legs[0].line = Some("x".repeat(21)),
            |d| d.actual.end = Some("25:00".into()),
            |d| d.actual.legs = vec![leg("bus", "08:00", "08:10"); 9],
        ];
        for mutate in cases {
            let mut details = crate::model::DetailsInput {
                planned: SectionInput { legs: vec![leg("regional", "07:58", "08:20")], ..Default::default() },
                actual: SectionInput::default(),
            };
            mutate(&mut details);
            let mut input = problem_input();
            input.details = Some(details);
            assert_eq!(field_of(story(&input, TODAY).unwrap_err()), "details");
        }
        let mut input = problem_input();
        input.refund = Some("maybe".into());
        assert_eq!(field_of(story(&input, TODAY).unwrap_err()), "refund");
    }

    fn field_of(err: ApiError) -> &'static str {
        match err {
            ApiError::Validation { field, .. } => field,
            other => panic!("unexpected error {other:?}"),
        }
    }

    #[test]
    fn valid_problem() {
        let story = story(&problem_input(), TODAY).unwrap();
        assert_eq!(story.origin, "Köln Hbf");
        assert_eq!(story.reasons, vec![Reason::Delay, Reason::MissedConnection]);
        assert_eq!(story.planned_minutes, Some(22));
        assert_eq!(story.delay_minutes, Some(46));
        assert_eq!(story.actual_minutes, Some(68));
        assert_eq!(story.comment, "Ersatzbus kam spät.");
    }

    #[test]
    fn did_not_travel() {
        let mut input = problem_input();
        input.alternatives = vec!["none".into()];
        input.actual_arrival = None;
        let story = story(&input, TODAY).unwrap();
        assert_eq!(story.delay_minutes, None);
        assert_eq!(story.actual_arrival, None);

        input.alternatives = vec!["none".into(), "taxi".into()];
        assert_eq!(field_of(super::story(&input, TODAY).unwrap_err()), "alternatives");
    }

    #[test]
    fn rejects_bad_problem_fields() {
        type Mutation = fn(&mut StoryInput);
        let cases: Vec<(Mutation, &str)> = vec![
            (|i| i.origin = "   ".into(), "origin"),
            (|i| i.destination = "x".repeat(81), "destination"),
            (|i| i.date = "2026-12-13".into(), "date"),
            (|i| i.date = "11.12.2026".into(), "date"),
            (|i| i.mode = "zeppelin".into(), "mode"),
            (|i| i.line = Some("x".repeat(21)), "line"),
            (|i| i.planned_departure = Some("7:58".into()), "planned_departure"),
            (|i| i.planned_arrival = Some("07:58".into()), "planned_arrival"),
            (|i| i.actual_arrival = None, "actual_arrival"),
            (|i| i.reasons = vec![], "reasons"),
            (|i| i.reasons = vec!["aliens".into()], "reasons"),
            (|i| i.alternatives = vec![], "alternatives"),
            (|i| i.cost_effect = Some("lots".into()), "cost_effect"),
            (|i| i.cost_amount_cents = Some(-1), "cost_amount_cents"),
            (|i| i.cost_amount_cents = Some(1_000_000), "cost_amount_cents"),
            (
                |i| {
                    i.cost_effect = Some("same".into());
                    i.cost_amount_cents = Some(100);
                },
                "cost_amount_cents",
            ),
            (|i| i.comment = Some("x".repeat(2001)), "comment"),
        ];
        for (mutate, field) in cases {
            let mut input = problem_input();
            mutate(&mut input);
            assert_eq!(field_of(story(&input, TODAY).unwrap_err()), field);
        }
    }

    #[test]
    fn tomorrow_is_allowed() {
        let mut input = problem_input();
        input.date = "2026-12-12".into();
        assert!(story(&input, TODAY).is_ok());
    }

    #[test]
    fn positive_requires_tag_or_text() {
        let mut input = StoryInput {
            kind: "positive".into(),
            date: "2026-12-10".into(),
            origin: "Hamburg".into(),
            destination: "Lübeck".into(),
            mode: "regional".into(),
            ..Default::default()
        };
        assert_eq!(field_of(story(&input, TODAY).unwrap_err()), "tags");
        input.tags = vec!["friendly_staff".into()];
        let ok = story(&input, TODAY).unwrap();
        assert_eq!(ok.tags, vec![Tag::FriendlyStaff]);
        assert_eq!(ok.planned_minutes, None);
        input.tags = vec![];
        input.comment = Some("Danke an die Zugbegleiterin!".into());
        assert!(story(&input, TODAY).is_ok());
    }
}
