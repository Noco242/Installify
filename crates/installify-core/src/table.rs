//! Liest Tabellen mit festen Spaltenbreiten, wie winget sie ausgibt.
//!
//! Die Spaltenüberschriften sind je nach Systemsprache anders
//! (`Version`/`Verfügbar`/`Available` ...). Der Parser hängt deshalb nur an der
//! Position der Spalten, nicht an ihren Namen.

use crate::text::visible_lines;
use unicode_width::UnicodeWidthChar;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

fn is_separator(line: &str) -> bool {
    let t = line.trim();
    t.len() >= 3 && t.chars().all(|c| c == '-' || c == ' ')
}

/// Startspalte (in Anzeigebreite) jedes Überschriftsworts.
fn column_starts(header: &str) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut pos = 0;
    let mut prev_space = true;
    for c in header.chars() {
        let is_space = c == ' ';
        if !is_space && prev_space {
            starts.push(pos);
        }
        prev_space = is_space;
        pos += c.width().unwrap_or(0);
    }
    starts
}

/// Schneidet eine Zeile an den Spaltengrenzen (in Anzeigebreite) auf.
fn split_row(line: &str, starts: &[usize]) -> Vec<String> {
    let mut cols = vec![String::new(); starts.len()];
    let mut pos = 0;
    for c in line.chars() {
        let idx = starts.iter().rposition(|&s| s <= pos).unwrap_or(0);
        cols[idx].push(c);
        pos += c.width().unwrap_or(0);
    }
    cols.into_iter().map(|c| c.trim().to_string()).collect()
}

/// Findet die erste Tabelle in der Ausgabe. Gibt `None` zurück, wenn es keine gibt
/// (z. B. "Es wurde kein Paket gefunden").
pub fn parse_table(raw: &str) -> Option<Table> {
    let lines = visible_lines(raw);
    let sep = lines.iter().position(|l| is_separator(l))?;
    if sep == 0 {
        return None;
    }
    let header = lines[sep - 1].trim_end();
    let starts = column_starts(header);
    if starts.len() < 2 {
        return None;
    }
    let headers = split_row(header, &starts);
    let rows = lines[sep + 1..]
        .iter()
        .take_while(|l| !l.trim().is_empty())
        .map(|l| split_row(l.trim_end(), &starts))
        .collect();
    Some(Table { headers, rows })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_simple_table() {
        let raw = "Name    ID       Version\n-----------------------\nFoo Bar Foo.Bar  1.0\nBaz     Baz.Baz  2.0 beta\n";
        let t = parse_table(raw).unwrap();
        assert_eq!(t.headers, vec!["Name", "ID", "Version"]);
        assert_eq!(t.rows[0], vec!["Foo Bar", "Foo.Bar", "1.0"]);
        assert_eq!(t.rows[1], vec!["Baz", "Baz.Baz", "2.0 beta"]);
    }

    #[test]
    fn stops_at_blank_line() {
        let raw = "A  B\n----\n1  2\n\n3 Updates\n";
        assert_eq!(parse_table(raw).unwrap().rows.len(), 1);
    }

    #[test]
    fn handles_wide_characters() {
        // "微信" ist 4 Zellen breit, aber nur 2 Zeichen lang.
        let raw = "Name  ID\n--------\n微信  Tencent.WeChat\n";
        let t = parse_table(raw).unwrap();
        assert_eq!(t.rows[0], vec!["微信", "Tencent.WeChat"]);
    }

    #[test]
    fn no_table_returns_none() {
        assert!(parse_table("Es wurde kein Paket gefunden.").is_none());
    }
}
