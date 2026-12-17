//! Statistics (V3/V4) and the PDF report (V5, original P0–P10).

mod aggregate;
pub mod format;
mod pdf;

pub use aggregate::{Aggregate, compute, line_min_mentions};
pub use pdf::{CompactEntry, ProblemEntry, ReportInput, load_input, render};
