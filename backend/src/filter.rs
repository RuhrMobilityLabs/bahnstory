//! Filters shared by the story list, the statistics and the PDF report (F9.6).
//! See docs/plan/10-v2-features.md (V2).

use serde::Deserialize;
use sqlx::{QueryBuilder, Sqlite};
use time::{Date, macros::format_description};

use crate::{
    error::{ApiError, ApiResult},
    text, validate,
};

/// Raw query parameters (all optional, empty = not set).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct FilterQuery {
    pub from: Option<String>,
    pub to: Option<String>,
    pub place: Option<String>,
    pub line: Option<String>,
}

/// Validated filter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    pub from: Option<String>,
    pub to: Option<String>,
    pub place: Option<String>,
    pub place_key: Option<String>,
    pub line: Option<String>,
    pub line_key: Option<String>,
}

impl Filter {
    pub fn parse(query: &FilterQuery) -> ApiResult<Self> {
        let from = date(query.from.as_deref(), "from")?;
        let to = date(query.to.as_deref(), "to")?;
        if let (Some(f), Some(t)) = (&from, &to)
            && f > t
        {
            return Err(ApiError::validation("to", "Das Ende des Zeitraums liegt vor dem Anfang."));
        }
        let place = validate::optional_text(query.place.as_deref(), validate::MAX_PLACE, "place")?;
        let line = validate::optional_text(query.line.as_deref(), validate::MAX_LINE, "line")?;
        let place_key = place.as_deref().map(text::place_key).filter(|k| !k.is_empty());
        let line_key = line.as_deref().map(text::line_key).filter(|k| !k.is_empty());
        Ok(Filter { from, to, place: place_key.as_ref().and(place), place_key, line: line_key.as_ref().and(line), line_key })
    }

    pub fn is_empty(&self) -> bool {
        self.from.is_none() && self.to.is_none() && self.place_key.is_none() && self.line_key.is_none()
    }

    /// Stable key for caches.
    pub fn cache_key(&self) -> String {
        format!(
            "{}|{}|{}|{}",
            self.from.as_deref().unwrap_or_default(),
            self.to.as_deref().unwrap_or_default(),
            self.place_key.as_deref().unwrap_or_default(),
            self.line_key.as_deref().unwrap_or_default()
        )
    }

    /// Append the conditions (`AND …`) for table alias-free `stories` columns.
    pub fn push_sql(&self, sql: &mut QueryBuilder<Sqlite>) {
        if let Some(from) = &self.from {
            sql.push(" AND travel_date >= ").push_bind(from.clone());
        }
        if let Some(to) = &self.to {
            sql.push(" AND travel_date <= ").push_bind(to.clone());
        }
        if let Some(key) = &self.place_key {
            sql.push(" AND (origin_key = ").push_bind(key.clone()).push(" OR destination_key = ").push_bind(key.clone()).push(")");
        }
        if let Some(key) = &self.line_key {
            sql.push(" AND EXISTS (SELECT 1 FROM json_each(stories.line_keys) WHERE value = ").push_bind(key.clone()).push(")");
        }
    }
}

fn date(value: Option<&str>, field: &'static str) -> ApiResult<Option<String>> {
    let Some(value) = value.map(str::trim).filter(|v| !v.is_empty()) else { return Ok(None) };
    let format = format_description!("[year]-[month]-[day]");
    Date::parse(value, &format)
        .map(|d| Some(d.format(&format).expect("formattable date")))
        .map_err(|_| ApiError::validation(field, "Bitte gib ein gültiges Datum an (JJJJ-MM-TT)."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_normalises() {
        let f = Filter::parse(&FilterQuery {
            from: Some("2026-01-01".into()),
            to: Some(" 2026-12-31 ".into()),
            place: Some("Köln Hbf".into()),
            line: Some("RE 5".into()),
        })
        .unwrap();
        assert_eq!(f.place_key.as_deref(), Some("koeln"));
        assert_eq!(f.line_key.as_deref(), Some("re5"));
        assert_eq!(f.cache_key(), "2026-01-01|2026-12-31|koeln|re5");
        assert!(Filter::parse(&FilterQuery::default()).unwrap().is_empty());
        assert!(Filter::parse(&FilterQuery { from: Some("2026-13-01".into()), ..Default::default() }).is_err());
        assert!(
            Filter::parse(&FilterQuery { from: Some("2026-02-01".into()), to: Some("2026-01-01".into()), ..Default::default() })
                .is_err()
        );
        // punctuation-only line is ignored
        assert!(Filter::parse(&FilterQuery { line: Some(" - ".into()), ..Default::default() }).unwrap().is_empty());
    }
}
