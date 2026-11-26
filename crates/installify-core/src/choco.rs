//! Chocolatey: Argumente bauen und `--limit-output`-Ausgaben lesen.

use crate::model::*;
use crate::text::{non_empty, visible_lines};
use std::path::{Path, PathBuf};

/// Sucht `choco.exe`. Nach einer frischen Installation steht Chocolatey noch
/// nicht im PATH dieses Prozesses, deshalb werden die üblichen Orte geprüft.
pub fn find_program(env_install_dir: Option<&str>) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(dir) = env_install_dir {
        candidates.push(Path::new(dir).join("bin").join("choco.exe"));
    }
    candidates.push(PathBuf::from(r"C:\ProgramData\chocolatey\bin\choco.exe"));
    candidates.into_iter().find(|p| p.exists())
}

fn spec(program: &str, args: &[&str]) -> CommandSpec {
    CommandSpec::new(program, args.iter().copied())
}

pub fn search_cmd(program: &str, query: &str, count: u32) -> CommandSpec {
    let page = format!("--page-size={count}");
    spec(program, &["search", query, "--limit-output", &page])
}

pub fn info_cmd(program: &str, id: &str) -> CommandSpec {
    spec(program, &["info", id])
}

pub fn list_cmd(program: &str) -> CommandSpec {
    spec(program, &["list", "--limit-output"])
}

pub fn outdated_cmd(program: &str) -> CommandSpec {
    spec(program, &["outdated", "--limit-output"])
}

pub fn action_cmd(program: &str, action: Action, id: &str) -> CommandSpec {
    let verb = match action {
        Action::Install => "install",
        Action::Upgrade => "upgrade",
        Action::Uninstall => "uninstall",
    };
    spec(program, &[verb, id, "-y", "--no-color"])
}

/// Chocolatey bricht ohne Adminrechte mit diesem Hinweis ab.
pub fn needs_elevation(output: &str) -> bool {
    let lower = output.to_lowercase();
    lower.contains("not running from an elevated")
        || lower.contains("access to the path") && lower.contains("denied")
}

fn pipe_rows(raw: &str) -> impl Iterator<Item = Vec<String>> + '_ {
    visible_lines(raw)
        .into_iter()
        .filter(|l| l.contains('|'))
        .map(|l| {
            l.trim()
                .split('|')
                .map(|p| p.trim().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|parts| parts.len() >= 2 && !parts[0].is_empty() && !parts[0].contains(' '))
}

/// `choco search --limit-output`: `id|version`
pub fn parse_search(raw: &str) -> Vec<Package> {
    pipe_rows(raw)
        .map(|p| Package {
            name: p[0].clone(),
            id: p[0].clone(),
            version: non_empty(&p[1]),
            source: Source::Chocolatey,
            matched: None,
            homepage: None,
            icon: None,
            downloads: None,
        })
        .collect()
}

/// Suche über die Web-API der Chocolatey-Community (wie `choco search`, aber
/// nach Beliebtheit sortiert, mit Titel, Website und Icon und deutlich schneller).
/// `curl.exe` ist seit Windows 10 1803 dabei.
pub fn api_search_cmd(query: &str, count: u32) -> CommandSpec {
    let term = percent_encode(&format!("'{}'", query.replace('\'', "''")));
    let url = format!(
        "https://community.chocolatey.org/api/v2/Search()?searchTerm={term}&targetFramework=''&includePrerelease=false&$top={count}&$orderby=DownloadCount%20desc&$filter=IsLatestVersion"
    );
    CommandSpec::new(
        "curl.exe",
        ["-s", "-f", "--compressed", "--max-time", "6", url.as_str()],
    )
}

fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~'".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn xml_unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Inhalt von `<tag ...>…</tag>`; leere oder selbstschließende Tags ergeben `None`.
fn xml_tag(entry: &str, tag: &str) -> Option<String> {
    let start = entry.find(&format!("<{tag}"))?;
    let rest = &entry[start + tag.len() + 1..];
    let gt = rest.find('>')?;
    if rest[..gt].ends_with('/') {
        return None;
    }
    let body = &rest[gt + 1..];
    let end = body.find(&format!("</{tag}>"))?;
    non_empty(xml_unescape(&body[..end]))
}

/// Entfernt Zusätze wie " (Install)" aus Chocolatey-Titeln.
fn clean_title(title: &str) -> String {
    let lower = title.to_lowercase();
    for suffix in [" (install)", " (installer)", " (portable)"] {
        if lower.ends_with(suffix) {
            return title[..title.len() - suffix.len()].trim().to_string();
        }
    }
    title.trim().to_string()
}

/// Liest die Atom-Antwort der Chocolatey-API.
pub fn parse_api_search(xml: &str) -> Vec<Package> {
    let mut out: Vec<Package> = xml
        .split("<entry>")
        .skip(1)
        .filter_map(|entry| {
            let id = xml_tag(entry, "title")?;
            let title = xml_tag(entry, "d:Title").map(|t| clean_title(&t));
            let https = |u: String| u.starts_with("https://").then_some(u);
            Some(Package {
                name: title
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| id.clone()),
                version: xml_tag(entry, "d:Version"),
                source: Source::Chocolatey,
                matched: None,
                homepage: xml_tag(entry, "d:ProjectUrl"),
                icon: xml_tag(entry, "d:IconUrl").and_then(https),
                downloads: xml_tag(entry, "d:DownloadCount").and_then(|d| d.parse().ok()),
                id,
            })
        })
        .collect();
    // "discord" und "discord.install" sind dieselbe App – das Meta-Paket genügt.
    let ids: Vec<String> = out.iter().map(|p| p.id.to_lowercase()).collect();
    out.retain(|p| {
        let id = p.id.to_lowercase();
        match id.rsplit_once('.') {
            Some((base, "install" | "portable")) => !ids.iter().any(|i| i == base),
            _ => true,
        }
    });
    out
}

/// `choco list --limit-output`: `id|version`
pub fn parse_list(raw: &str) -> Vec<InstalledPackage> {
    pipe_rows(raw)
        .map(|p| InstalledPackage {
            name: p[0].clone(),
            id: p[0].clone(),
            version: non_empty(&p[1]),
            available: None,
            source: Some(Source::Chocolatey),
        })
        .collect()
}

/// `choco outdated --limit-output`: `id|aktuell|verfügbar|angeheftet`
pub fn parse_outdated(raw: &str) -> Vec<InstalledPackage> {
    pipe_rows(raw)
        .filter(|p| p.len() >= 3)
        .map(|p| InstalledPackage {
            name: p[0].clone(),
            id: p[0].clone(),
            version: non_empty(&p[1]),
            available: non_empty(&p[2]),
            source: Some(Source::Chocolatey),
        })
        .collect()
}

/// `choco info <id>` – lockeres Format mit `Schlüssel: Wert`-Zeilen.
pub fn parse_info(raw: &str, id: &str) -> Option<PackageDetails> {
    let lines = visible_lines(raw);
    let mut d = PackageDetails {
        id: id.to_string(),
        name: id.to_string(),
        ..Default::default()
    };
    let mut found = false;
    let mut in_description = false;
    let mut description: Vec<String> = Vec::new();

    for line in &lines {
        let t = line.trim();
        // Kopfzeile: "firefox 160.0.1 [Approved]"
        if !found {
            let mut parts = t.split_whitespace();
            if parts.next().is_some_and(|w| w.eq_ignore_ascii_case(id)) {
                d.version = parts.next().map(String::from);
                found = true;
            }
            continue;
        }
        // "Title: Mozilla Firefox | Published: 9/10/2025"
        let first = t.split(" | ").next().unwrap_or(t);
        if let Some((key, value)) = first.split_once(": ") {
            let key = key.trim();
            let value = value.trim().to_string();
            in_description = false;
            match key {
                "Title" => d.name = value,
                "Software Site" => d.homepage = non_empty(value),
                "Software License" => d.license_url = non_empty(value),
                "Tags" => d.tags = value.split_whitespace().map(String::from).collect(),
                "Summary" if d.description.is_none() => d.description = non_empty(value),
                "Description" => {
                    in_description = true;
                    description.push(value);
                }
                "Package Maintainer(s)" => d.publisher = non_empty(value),
                "Software Author(s)" | "Author(s)" => d.author = non_empty(value),
                "Release Notes" => d.release_notes_url = non_empty(value),
                _ => {}
            }
        } else if in_description && !t.is_empty() && !t.contains(" packages found") {
            description.push(t.to_string());
        }
    }
    if !found {
        return None;
    }
    if let Some(desc) = non_empty(description.join("\n")) {
        d.description = Some(desc);
    }
    Some(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_limit_output() {
        let raw = "Chocolatey v2.4.3\nfirefox|160.0.1\nfirefox-nightly|162.0.1.2026112409-alpha\n";
        let r = parse_search(raw);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].id, "firefox");
        assert_eq!(r[0].version.as_deref(), Some("160.0.1"));
    }

    #[test]
    fn parses_api_search() {
        let xml = r#"<feed><entry><id>x</id><title type="text">discord.install</title><m:properties><d:Version>1.0.9269</d:Version><d:Title>Discord (Install)</d:Title><d:IconUrl>https://cdn.example/discord.svg</d:IconUrl><d:ProjectUrl>https://discord.com/</d:ProjectUrl></m:properties></entry>
<entry><title type="text">discord</title><m:properties><d:Version>1.0.9269</d:Version><d:Title>Discord</d:Title><d:DownloadCount m:type="Edm.Int32">1164291</d:DownloadCount><d:IconUrl m:null="true" /><d:ProjectUrl>https://discord.com/</d:ProjectUrl></m:properties></entry>
<entry><title type="text">tom&amp;jerry</title><m:properties><d:Version>1</d:Version><d:Title></d:Title><d:IconUrl>http://insecure/x.png</d:IconUrl></m:properties></entry></feed>"#;
        let r = parse_api_search(xml);
        assert_eq!(r.len(), 2, "{r:?}");
        assert_eq!(r[0].id, "discord");
        assert_eq!(r[0].name, "Discord");
        assert_eq!(r[0].icon, None);
        assert_eq!(r[0].downloads, Some(1_164_291));
        assert_eq!(r[0].homepage.as_deref(), Some("https://discord.com/"));
        assert_eq!(r[1].id, "tom&jerry");
        assert_eq!(r[1].name, "tom&jerry");
        assert_eq!(r[1].icon, None, "nur https-Icons");
    }

    #[test]
    fn api_query_is_encoded() {
        let c = api_search_cmd("it's a & b", 10);
        let url = c.args.last().unwrap();
        assert!(url.contains("searchTerm='it''s%20a%20%26%20b'"), "{url}");
        assert!(url.contains("$top=10"));
    }

    #[test]
    fn parses_outdated() {
        let raw = "git|2.45.0|2.47.1|false\n";
        let r = parse_outdated(raw);
        assert_eq!(r[0].available.as_deref(), Some("2.47.1"));
    }

    #[test]
    fn parses_info() {
        let raw = "Chocolatey v2.4.3\nfirefox 160.0.1 [Approved]\n Title: Mozilla Firefox | Published: 10.11.2026\n Software Site: https://www.mozilla.org/firefox/\n Software License: https://www.mozilla.org/MPL/2.0/\n Tags: browser mozilla firefox\n Summary: Bringing together all kinds of awesomeness\n Description: Firefox is a free web browser.\n  It is fast.\n\n1 packages found.\n";
        let d = parse_info(raw, "firefox").unwrap();
        assert_eq!(d.name, "Mozilla Firefox");
        assert_eq!(d.version.as_deref(), Some("160.0.1"));
        assert_eq!(
            d.homepage.as_deref(),
            Some("https://www.mozilla.org/firefox/")
        );
        assert_eq!(d.tags, vec!["browser", "mozilla", "firefox"]);
        assert_eq!(
            d.description.as_deref(),
            Some("Firefox is a free web browser.\nIt is fast.")
        );
    }

    #[test]
    fn detects_missing_admin_rights() {
        assert!(needs_elevation(
            "Chocolatey detected you are not running from an elevated command shell"
        ));
        assert!(!needs_elevation("The install of git was successful."));
    }

    #[test]
    fn action_is_unattended() {
        let c = action_cmd("choco", Action::Install, "git");
        assert_eq!(c.args, vec!["install", "git", "-y", "--no-color"]);
    }
}
