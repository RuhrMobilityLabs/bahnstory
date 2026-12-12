//! Import of a GTFS stop list as place suggestions (V8, original F4.4).
//!
//! `bahnstory import-stops <stops.txt>` keeps stations (`location_type` = 1) and stops
//! without a parent station, deduplicates the names and replaces the previously imported
//! set (`places.builtin = 2`). Built-in cities and places used in stories are kept.
//! Data sources and a cron example: docs/operations.md.

use std::{collections::BTreeSet, io::Read};

use anyhow::{Context, bail};
use sqlx::SqlitePool;

use crate::{text, validate::MAX_PLACE};

/// Read the stop names from a GTFS `stops.txt` (CSV with header).
pub fn read_stop_names(input: impl Read) -> anyhow::Result<BTreeSet<String>> {
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(input);
    let headers = reader.headers().context("reading the CSV header")?.clone();
    let column = |name: &str| headers.iter().position(|h| h.trim_start_matches('\u{feff}').trim() == name);
    let Some(name_col) = column("stop_name") else { bail!("stops.txt has no stop_name column") };
    let location_col = column("location_type");
    let parent_col = column("parent_station");

    let mut names = BTreeSet::new();
    for record in reader.records() {
        let record = record.context("reading a CSV line")?;
        let field = |col: Option<usize>| col.and_then(|c| record.get(c)).map(str::trim).unwrap_or_default();
        let location_type = field(location_col);
        let parent = field(parent_col);
        let is_station = location_type == "1";
        let is_standalone_stop = matches!(location_type, "" | "0") && parent.is_empty();
        if !(is_station || is_standalone_stop) {
            continue;
        }
        let name = text::clean(field(Some(name_col)), false);
        if !name.is_empty() && name.chars().count() <= MAX_PLACE {
            names.insert(name);
        }
    }
    Ok(names)
}

/// Replace the imported stop set. Returns the number of imported names.
pub async fn import(pool: &SqlitePool, names: &BTreeSet<String>) -> anyhow::Result<usize> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE places SET builtin = 0 WHERE builtin = 2").execute(&mut *tx).await?;
    for name in names {
        sqlx::query(
            "INSERT INTO places (name, folded, builtin, uses) VALUES (?, ?, 2, 0)
             ON CONFLICT (name) DO UPDATE SET builtin = MAX(builtin, 2) WHERE builtin = 0",
        )
        .bind(name)
        .bind(text::fold(name))
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query("DELETE FROM places WHERE builtin = 0 AND uses <= 0").execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(names.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_gtfs_stops() {
        let csv = "\u{feff}stop_id,stop_name,stop_lat,stop_lon,location_type,parent_station\n\
                   1,Köln Hbf,50.9,6.9,1,\n\
                   2,Köln Hbf,50.9,6.9,0,1\n\
                   3,\"Köln, Neumarkt\",50.9,6.9,,\n\
                   4,Gleis 3,50.9,6.9,0,1\n\
                   5,Bonn Hbf,50.7,7.1,1,\n\
                   6,Eingang Nord,50.7,7.1,2,5\n";
        let names = read_stop_names(csv.as_bytes()).unwrap();
        assert_eq!(names.into_iter().collect::<Vec<_>>(), vec!["Bonn Hbf", "Köln Hbf", "Köln, Neumarkt"]);
        assert!(read_stop_names("a,b\n1,2\n".as_bytes()).is_err());
    }
}
