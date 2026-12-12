//! Text normalisation helpers.

/// Normalise user-supplied text:
/// - `\r\n`/`\r` become `\n`; newlines are kept only if `multiline`, otherwise become spaces,
/// - other control characters and bidirectional override/isolate characters (which can be
///   used to visually spoof text) are removed,
/// - runs of spaces/tabs collapse to one space, at most two consecutive newlines are kept,
/// - leading/trailing whitespace is trimmed.
pub fn clean(input: &str, multiline: bool) -> String {
    let mut out = String::with_capacity(input.len());
    let mut pending_space = false;
    let mut newlines = 0usize;
    let input = input.replace("\r\n", "\n").replace('\r', "\n");
    for ch in input.chars() {
        if ch == '\n' && multiline {
            pending_space = false;
            if !out.is_empty() && newlines < 2 {
                // drop trailing spaces before a newline
                while out.ends_with(' ') {
                    out.pop();
                }
                out.push('\n');
            }
            newlines += 1;
            continue;
        }
        if ch == '\n' || ch == '\t' || ch == ' ' || ch == '\u{00A0}' {
            pending_space = true;
            continue;
        }
        if ch.is_control() || is_bidi_control(ch) || ch == '\u{FEFF}' {
            continue;
        }
        if pending_space && !out.is_empty() && !out.ends_with('\n') {
            out.push(' ');
        }
        pending_space = false;
        newlines = 0;
        out.push(ch);
    }
    out.trim_end().to_owned()
}

fn is_bidi_control(ch: char) -> bool {
    matches!(ch, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}')
}

/// Fold text for case-insensitive search: lowercase (full Unicode) and German umlauts
/// expanded, so that "Köln", "KÖLN" and "Koeln" all match "koeln".
pub fn fold(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars().flat_map(char::to_lowercase) {
        match ch {
            'ä' => out.push_str("ae"),
            'ö' => out.push_str("oe"),
            'ü' => out.push_str("ue"),
            'ß' => out.push_str("ss"),
            c => out.push(c),
        }
    }
    out
}

/// Escape `%`, `_` and `\` for use in `LIKE ... ESCAPE '\'`.
pub fn escape_like(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if matches!(ch, '%' | '_' | '\\') {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

/// Station suffixes that are ignored when grouping places ("Köln Hbf" = "Köln").
const STATION_SUFFIXES: &[&str] = &["hbf", "hbf.", "hauptbahnhof", "bahnhof", "bf", "bf.", "zob"];

/// Place name without a trailing station suffix, original spelling kept.
pub fn place_display(name: &str) -> String {
    let trimmed = name.trim();
    if let Some((head, last)) = trimmed.rsplit_once(' ')
        && STATION_SUFFIXES.contains(&last.to_lowercase().as_str())
        && !head.trim().is_empty()
    {
        return head.trim_end_matches([' ', ',']).to_owned();
    }
    trimmed.to_owned()
}

/// Grouping/filter key of a place: folded, without station suffix.
pub fn place_key(name: &str) -> String {
    fold(&place_display(name))
}

/// Grouping/filter key of a line: folded, letters and digits only ("RE 5" = "re5").
pub fn line_key(line: &str) -> String {
    fold(line).chars().filter(|c| c.is_alphanumeric()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_single_line() {
        assert_eq!(clean("  Köln\t Hbf \n ", false), "Köln Hbf");
        assert_eq!(clean("a\u{202E}b\u{0007}c", false), "abc");
    }

    #[test]
    fn cleans_multiline() {
        assert_eq!(clean("Zeile 1  \r\n\r\n\r\n\r\nZeile 2\n", true), "Zeile 1\n\nZeile 2");
        assert_eq!(clean("\n\nText", true), "Text");
    }

    #[test]
    fn folds() {
        assert_eq!(fold("KÖLN Straße"), "koeln strasse");
        assert_eq!(fold("Koeln"), "koeln");
    }

    #[test]
    fn escapes_like() {
        assert_eq!(escape_like("50%_a\\b"), "50\\%\\_a\\\\b");
    }

    #[test]
    fn keys() {
        assert_eq!(place_display("Köln Hbf"), "Köln");
        assert_eq!(place_display("Frankfurt (Main) Hauptbahnhof"), "Frankfurt (Main)");
        assert_eq!(place_display("Hbf"), "Hbf");
        assert_eq!(place_display("Bonn, Bf"), "Bonn");
        assert_eq!(place_key("KÖLN HBF"), "koeln");
        assert_eq!(place_key("Koeln"), "koeln");
        assert_eq!(line_key("RE 5"), "re5");
        assert_eq!(line_key("re-5"), "re5");
        assert_eq!(line_key("Bus 607"), "bus607");
    }
}
