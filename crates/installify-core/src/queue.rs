//! Warteschlange für Installationen, Updates und Deinstallationen.
//!
//! Reiner Zustand ohne Prozesse: Der Worker in der App holt sich mit
//! [`JobQueue::start_next`] den nächsten Auftrag und meldet Fortschritt und
//! Ergebnis zurück. Aufträge laufen nacheinander, weil sich parallele
//! Installer (vor allem MSI) gegenseitig blockieren.

use crate::model::{Action, Source};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

impl JobStatus {
    pub fn is_active(self) -> bool {
        matches!(self, JobStatus::Queued | JobStatus::Running)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobRequest {
    pub package_id: String,
    pub name: String,
    pub source: Option<Source>,
    pub action: Action,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: u64,
    pub package_id: String,
    pub name: String,
    pub source: Option<Source>,
    pub action: Action,
    pub status: JobStatus,
    /// 0.0 bis 1.0, `None` wenn unbekannt.
    pub progress: Option<f32>,
    pub message: Option<String>,
    pub error: Option<String>,
    /// AppID aus dem Startmenü, falls das Programm geöffnet werden kann.
    pub launch_target: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CancelOutcome {
    /// Auftrag war noch nicht gestartet und ist jetzt abgebrochen.
    Dequeued,
    /// Auftrag läuft gerade; der laufende Prozess muss beendet werden.
    MustKill,
    NotFound,
}

#[derive(Debug, Default)]
pub struct JobQueue {
    jobs: Vec<Job>,
    next_id: u64,
}

impl JobQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// Fügt einen Auftrag hinzu. Gibt `None` zurück, wenn derselbe Auftrag schon
    /// wartet oder läuft.
    pub fn enqueue(&mut self, req: JobRequest) -> Option<u64> {
        let duplicate = self.jobs.iter().any(|j| {
            j.status.is_active()
                && j.package_id == req.package_id
                && j.source == req.source
                && j.action == req.action
        });
        if duplicate {
            return None;
        }
        self.next_id += 1;
        self.jobs.push(Job {
            id: self.next_id,
            package_id: req.package_id,
            name: req.name,
            source: req.source,
            action: req.action,
            status: JobStatus::Queued,
            progress: None,
            message: None,
            error: None,
            launch_target: None,
        });
        Some(self.next_id)
    }

    pub fn is_busy(&self) -> bool {
        self.jobs.iter().any(|j| j.status == JobStatus::Running)
    }

    /// Startet den ältesten wartenden Auftrag, sofern gerade keiner läuft.
    pub fn start_next(&mut self) -> Option<Job> {
        if self.is_busy() {
            return None;
        }
        let job = self
            .jobs
            .iter_mut()
            .find(|j| j.status == JobStatus::Queued)?;
        job.status = JobStatus::Running;
        Some(job.clone())
    }

    fn get_mut(&mut self, id: u64) -> Option<&mut Job> {
        self.jobs.iter_mut().find(|j| j.id == id)
    }

    /// Aktualisiert den Fortschritt. Gibt `true` zurück, wenn sich etwas
    /// Sichtbares geändert hat (Fortschritt um mindestens 1 % oder neue Meldung),
    /// damit die Oberfläche nicht mit Ereignissen geflutet wird.
    pub fn set_progress(
        &mut self,
        id: u64,
        progress: Option<f32>,
        message: Option<String>,
    ) -> bool {
        let Some(job) = self.get_mut(id) else {
            return false;
        };
        let mut changed = false;
        if let Some(p) = progress {
            let old = job.progress.unwrap_or(-1.0);
            if (p - old).abs() >= 0.01 || (p >= 1.0 && old < 1.0) {
                job.progress = Some(p);
                changed = true;
            }
        }
        if message.is_some() && message != job.message {
            job.message = message;
            changed = true;
        }
        changed
    }

    pub fn succeed(&mut self, id: u64, launch_target: Option<String>) {
        if let Some(job) = self.get_mut(id) {
            job.status = JobStatus::Succeeded;
            job.progress = Some(1.0);
            job.error = None;
            job.launch_target = launch_target;
        }
    }

    pub fn fail(&mut self, id: u64, error: String) {
        if let Some(job) = self.get_mut(id) {
            job.status = JobStatus::Failed;
            job.error = Some(error);
        }
    }

    pub fn cancel(&mut self, id: u64) -> CancelOutcome {
        match self.get_mut(id) {
            Some(job) if job.status == JobStatus::Queued => {
                job.status = JobStatus::Cancelled;
                CancelOutcome::Dequeued
            }
            Some(job) if job.status == JobStatus::Running => CancelOutcome::MustKill,
            _ => CancelOutcome::NotFound,
        }
    }

    pub fn mark_cancelled(&mut self, id: u64) {
        if let Some(job) = self.get_mut(id) {
            job.status = JobStatus::Cancelled;
        }
    }

    /// Setzt einen fehlgeschlagenen oder abgebrochenen Auftrag erneut in die Warteschlange.
    pub fn retry(&mut self, id: u64) -> bool {
        match self.get_mut(id) {
            Some(job) if matches!(job.status, JobStatus::Failed | JobStatus::Cancelled) => {
                job.status = JobStatus::Queued;
                job.progress = None;
                job.message = None;
                job.error = None;
                true
            }
            _ => false,
        }
    }

    pub fn clear_finished(&mut self) {
        self.jobs.retain(|j| j.status.is_active());
    }

    pub fn get(&self, id: u64) -> Option<&Job> {
        self.jobs.iter().find(|j| j.id == id)
    }

    pub fn snapshot(&self) -> Vec<Job> {
        self.jobs.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(id: &str) -> JobRequest {
        JobRequest {
            package_id: id.into(),
            name: id.into(),
            source: Some(Source::Winget),
            action: Action::Install,
        }
    }

    #[test]
    fn runs_in_fifo_order_one_at_a_time() {
        let mut q = JobQueue::new();
        let a = q.enqueue(req("A")).unwrap();
        let b = q.enqueue(req("B")).unwrap();
        assert_eq!(q.start_next().unwrap().id, a);
        assert!(q.start_next().is_none(), "nur ein Auftrag gleichzeitig");
        q.succeed(a, None);
        assert_eq!(q.start_next().unwrap().id, b);
    }

    #[test]
    fn rejects_duplicates_while_active() {
        let mut q = JobQueue::new();
        let a = q.enqueue(req("A")).unwrap();
        assert!(q.enqueue(req("A")).is_none());
        q.start_next();
        q.succeed(a, None);
        assert!(
            q.enqueue(req("A")).is_some(),
            "nach Abschluss wieder erlaubt"
        );
    }

    #[test]
    fn cancel_queued_and_running() {
        let mut q = JobQueue::new();
        let a = q.enqueue(req("A")).unwrap();
        let b = q.enqueue(req("B")).unwrap();
        q.start_next();
        assert_eq!(q.cancel(b), CancelOutcome::Dequeued);
        assert_eq!(q.cancel(a), CancelOutcome::MustKill);
        q.mark_cancelled(a);
        assert_eq!(q.cancel(a), CancelOutcome::NotFound);
        assert!(q.start_next().is_none());
    }

    #[test]
    fn progress_is_throttled() {
        let mut q = JobQueue::new();
        let a = q.enqueue(req("A")).unwrap();
        assert!(q.set_progress(a, Some(0.10), None));
        assert!(!q.set_progress(a, Some(0.105), None));
        assert!(q.set_progress(a, Some(0.2), None));
        assert!(q.set_progress(a, None, Some("Installiere".into())));
        assert!(!q.set_progress(a, None, Some("Installiere".into())));
    }

    #[test]
    fn retry_and_clear() {
        let mut q = JobQueue::new();
        let a = q.enqueue(req("A")).unwrap();
        q.start_next();
        q.fail(a, "kaputt".into());
        assert!(q.retry(a));
        assert_eq!(q.get(a).unwrap().status, JobStatus::Queued);
        q.start_next();
        q.succeed(a, Some("app".into()));
        assert_eq!(q.get(a).unwrap().launch_target.as_deref(), Some("app"));
        q.clear_finished();
        assert!(q.snapshot().is_empty());
    }
}
