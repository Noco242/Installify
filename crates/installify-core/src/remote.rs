//! Fernsteuerung von Installify durch andere Programme auf demselben Rechner,
//! z. B. das Logi-Options+-Plugin oder später ein MCP-Server.
//!
//! Transport: eine Named Pipe pro Windows-Benutzer ([`pipe_name`]). Über sie laufen
//! JSON-Zeilen (eine Nachricht pro Zeile, UTF-8, `\n` am Ende):
//!
//! ```text
//! → {"id":1,"method":"installUpdates"}
//! ← {"id":1,"ok":true,"result":{"queued":3}}
//! → {"id":2,"method":"subscribe"}
//! ← {"id":2,"ok":true,"result":null}
//! ← {"event":"jobFinished","jobId":7,"name":"Git","action":"upgrade","status":"succeeded"}
//! ```
//!
//! Antworten tragen die `id` der Anfrage; Ereignisse haben stattdessen `event`.
//! Dieses Modul enthält nur das Protokoll (reine Funktionen); die Pipe selbst
//! lebt in der App (`src-tauri/src/remote.rs`).

use crate::model::Action;
use crate::queue::{Job, JobStatus};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Wird erhöht, wenn sich das Protokoll inkompatibel ändert.
pub const PROTOCOL_VERSION: u32 = 1;

/// Name der Pipe für einen Windows-Benutzer. Pro Benutzer eine eigene Pipe,
/// damit sich angemeldete Benutzer nicht gegenseitig steuern.
pub fn pipe_name(user: &str) -> String {
    let clean: String = user
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    format!(r"\\.\pipe\installify-{clean}")
}

/// Was ein Client von Installify will.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Method {
    /// Lebenszeichen und Protokollversion.
    Ping,
    /// Hauptfenster zeigen.
    Show,
    /// Kurzer Zustand: Warteschlange und bekannte Updates.
    Status,
    /// Nach Updates suchen (läuft im Hintergrund, Ergebnis als Ereignis).
    CheckUpdates,
    /// Alle bekannten Updates in die Warteschlange stellen.
    InstallUpdates,
    /// Ab jetzt Ereignisse auf dieser Verbindung schicken.
    Subscribe,
}

impl Method {
    /// Kommandozeilenschalter, mit dem sich dieselbe Aktion auslösen lässt
    /// (`installify.exe --install-updates`), auch wenn Installify schon läuft.
    pub fn cli_flag(self) -> Option<&'static str> {
        match self {
            Method::Show => Some("--show"),
            Method::CheckUpdates => Some("--check-updates"),
            Method::InstallUpdates => Some("--install-updates"),
            Method::Ping | Method::Status | Method::Subscribe => None,
        }
    }

    /// Erste Aktion, die in den Argumenten steht.
    pub fn from_args<S: AsRef<str>>(args: &[S]) -> Option<Method> {
        const ALL: [Method; 3] = [Method::Show, Method::CheckUpdates, Method::InstallUpdates];
        args.iter()
            .find_map(|a| ALL.into_iter().find(|m| m.cli_flag() == Some(a.as_ref())))
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Request {
    /// Vom Client frei gewählt, kommt in der Antwort zurück.
    #[serde(default)]
    pub id: Value,
    pub method: Method,
    /// Für künftige Methoden mit Parametern (z. B. Installieren per Paket-ID).
    #[serde(default)]
    pub params: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Response {
    pub id: Value,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl Response {
    pub fn ok(id: Value, result: Value) -> Self {
        Self {
            id,
            ok: true,
            result: Some(result),
            error: None,
        }
    }

    pub fn err(id: Value, error: impl Into<String>) -> Self {
        Self {
            id,
            ok: false,
            result: None,
            error: Some(error.into()),
        }
    }

    pub fn to_line(&self) -> String {
        let mut s = serde_json::to_string(self).unwrap_or_default();
        s.push('\n');
        s
    }
}

/// Liest eine Zeile. Bei kaputtem JSON oder unbekannter Methode kommt die
/// passende Fehlerantwort zurück (mit der `id`, falls sie lesbar war).
pub fn parse_request(line: &str) -> Result<Request, Response> {
    let value: Value = serde_json::from_str(line.trim())
        .map_err(|e| Response::err(Value::Null, format!("Ungültiges JSON: {e}")))?;
    let id = value.get("id").cloned().unwrap_or(Value::Null);
    serde_json::from_value(value).map_err(|e| Response::err(id, format!("Ungültige Anfrage: {e}")))
}

/// Ereignisse, die abonnierte Clients bekommen.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "event", rename_all = "camelCase")]
pub enum Event {
    /// Ein Auftrag ist fertig (erfolgreich, fehlgeschlagen oder abgebrochen).
    #[serde(rename_all = "camelCase")]
    JobFinished {
        job_id: u64,
        name: String,
        action: Action,
        status: JobStatus,
    },
    /// Die Warteschlange ist leer geworden; Bilanz seit sie zuletzt leer war.
    #[serde(rename_all = "camelCase")]
    QueueIdle { succeeded: u32, failed: u32 },
    /// Neue Liste verfügbarer Updates (nach jeder Prüfung).
    #[serde(rename_all = "camelCase")]
    UpdatesChanged { count: usize },
}

impl Event {
    pub fn to_line(&self) -> String {
        let mut s = serde_json::to_string(self).unwrap_or_default();
        s.push('\n');
        s
    }
}

/// Leitet aus aufeinanderfolgenden Schnappschüssen der Warteschlange
/// Ereignisse ab. So braucht der Worker nichts davon zu wissen.
#[derive(Debug, Default)]
pub struct JobWatcher {
    last: HashMap<u64, JobStatus>,
    succeeded: u32,
    failed: u32,
}

impl JobWatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, jobs: &[Job]) -> Vec<Event> {
        let mut events = Vec::new();
        let was_busy = self.last.values().any(|s| s.is_active());
        for job in jobs {
            // Nur Wechsel von aktiv zu fertig zählen; ein Auftrag, den wir nie
            // aktiv gesehen haben, ist nicht neu fertig.
            let was_active = self.last.get(&job.id).is_some_and(|s| s.is_active());
            let finished_now = was_active && !job.status.is_active();
            if finished_now {
                match job.status {
                    JobStatus::Succeeded => self.succeeded += 1,
                    JobStatus::Failed => self.failed += 1,
                    _ => {}
                }
                events.push(Event::JobFinished {
                    job_id: job.id,
                    name: job.name.clone(),
                    action: job.action,
                    status: job.status,
                });
            }
        }
        self.last = jobs.iter().map(|j| (j.id, j.status)).collect();
        let busy = jobs.iter().any(|j| j.status.is_active());
        if was_busy && !busy {
            events.push(Event::QueueIdle {
                succeeded: self.succeeded,
                failed: self.failed,
            });
            self.succeeded = 0;
            self.failed = 0;
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn job(id: u64, status: JobStatus) -> Job {
        Job {
            id,
            package_id: format!("Pkg.{id}"),
            name: format!("Paket {id}"),
            source: None,
            action: Action::Upgrade,
            status,
            progress: None,
            message: None,
            error: None,
            launch_target: None,
        }
    }

    #[test]
    fn pipe_name_is_per_user_and_safe() {
        assert_eq!(pipe_name("Hirsc"), r"\\.\pipe\installify-hirsc");
        assert_eq!(pipe_name("Max Müller"), r"\\.\pipe\installify-max_m_ller");
        assert_eq!(pipe_name(r"a\b"), r"\\.\pipe\installify-a_b");
    }

    #[test]
    fn parses_requests() {
        let r = parse_request(r#"{"id":5,"method":"installUpdates"}"#).unwrap();
        assert_eq!(r.id, json!(5));
        assert_eq!(r.method, Method::InstallUpdates);
        let r = parse_request("{\"method\":\"ping\"}\r\n").unwrap();
        assert_eq!(r.id, Value::Null);
        assert_eq!(r.method, Method::Ping);
    }

    #[test]
    fn bad_requests_give_errors_with_id() {
        let e = parse_request(r#"{"id":"a","method":"formatC"}"#).unwrap_err();
        assert_eq!(e.id, json!("a"));
        assert!(!e.ok);
        let e = parse_request("kein json").unwrap_err();
        assert_eq!(e.id, Value::Null);
        assert!(e.error.unwrap().starts_with("Ungültiges JSON"));
    }

    #[test]
    fn responses_are_single_lines() {
        let line = Response::ok(json!(1), json!({"queued": 2})).to_line();
        assert_eq!(line, "{\"id\":1,\"ok\":true,\"result\":{\"queued\":2}}\n");
        let line = Response::err(json!(2), "nein").to_line();
        assert_eq!(line, "{\"id\":2,\"ok\":false,\"error\":\"nein\"}\n");
    }

    #[test]
    fn events_serialize_with_tag() {
        let e = Event::JobFinished {
            job_id: 7,
            name: "Git".into(),
            action: Action::Upgrade,
            status: JobStatus::Failed,
        };
        assert_eq!(
            serde_json::to_value(&e).unwrap(),
            json!({"event":"jobFinished","jobId":7,"name":"Git","action":"upgrade","status":"failed"})
        );
        assert_eq!(
            Event::UpdatesChanged { count: 3 }.to_line(),
            "{\"event\":\"updatesChanged\",\"count\":3}\n"
        );
    }

    #[test]
    fn cli_flags_round_trip() {
        assert_eq!(
            Method::from_args(&["installify.exe", "--background", "--install-updates"]),
            Some(Method::InstallUpdates)
        );
        assert_eq!(Method::from_args(&["installify.exe"]), None);
        assert_eq!(Method::Show.cli_flag(), Some("--show"));
    }

    #[test]
    fn watcher_reports_finished_jobs_and_idle() {
        let mut w = JobWatcher::new();
        assert!(
            w.update(&[job(1, JobStatus::Running), job(2, JobStatus::Queued)])
                .is_empty()
        );
        // Fortschritt ohne Statuswechsel: nichts.
        assert!(
            w.update(&[job(1, JobStatus::Running), job(2, JobStatus::Queued)])
                .is_empty()
        );

        let ev = w.update(&[job(1, JobStatus::Succeeded), job(2, JobStatus::Running)]);
        assert_eq!(ev.len(), 1);
        assert!(matches!(
            ev[0],
            Event::JobFinished {
                job_id: 1,
                status: JobStatus::Succeeded,
                ..
            }
        ));

        let ev = w.update(&[job(1, JobStatus::Succeeded), job(2, JobStatus::Failed)]);
        assert_eq!(ev.len(), 2);
        assert!(matches!(
            ev[0],
            Event::JobFinished {
                job_id: 2,
                status: JobStatus::Failed,
                ..
            }
        ));
        assert_eq!(
            ev[1],
            Event::QueueIdle {
                succeeded: 1,
                failed: 1
            }
        );

        // Erneut dieselbe Liste: keine doppelten Meldungen.
        assert!(
            w.update(&[job(1, JobStatus::Succeeded), job(2, JobStatus::Failed)])
                .is_empty()
        );
    }

    #[test]
    fn watcher_ignores_jobs_it_never_saw_running() {
        let mut w = JobWatcher::new();
        assert!(w.update(&[job(1, JobStatus::Succeeded)]).is_empty());
    }

    #[test]
    fn retried_job_reports_again() {
        let mut w = JobWatcher::new();
        w.update(&[job(1, JobStatus::Running)]);
        w.update(&[job(1, JobStatus::Failed)]);
        w.update(&[job(1, JobStatus::Queued)]);
        let ev = w.update(&[job(1, JobStatus::Succeeded)]);
        assert_eq!(
            ev[1],
            Event::QueueIdle {
                succeeded: 1,
                failed: 0
            }
        );
    }
}
