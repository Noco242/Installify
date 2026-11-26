//! Startet Prozesse unsichtbar (ohne Konsolenfenster) und liest ihre Ausgabe.

use crate::model::{CommandSpec, CoreError};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;
use tokio::sync::oneshot;

/// Windows: `CREATE_NO_WINDOW`, damit kein Konsolenfenster aufblitzt.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn command(spec: &CommandSpec) -> Command {
    let mut cmd = Command::new(&spec.program);
    cmd.args(&spec.args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

#[derive(Debug, Clone)]
pub struct Output {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Führt einen Befehl aus und wartet höchstens `timeout`.
pub async fn run(spec: &CommandSpec, timeout: Duration) -> Result<Output, CoreError> {
    let child = command(spec).spawn()?;
    let out = tokio::time::timeout(timeout, child.wait_with_output())
        .await
        .map_err(|_| {
            CoreError::Command(format!(
                "{} hat nicht rechtzeitig geantwortet",
                spec.program
            ))
        })??;
    Ok(Output {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    })
}

#[derive(Debug, Clone)]
pub struct StreamResult {
    /// `None`, wenn der Prozess abgebrochen wurde.
    pub code: Option<i32>,
    /// Die letzten Zeilen der Ausgabe (für Fehlermeldungen).
    pub tail: Vec<String>,
}

const TAIL_LINES: usize = 30;

/// Teilt einen Bytestrom an `\r` und `\n` in Zeilen.
#[derive(Default)]
pub struct LineSplitter {
    buf: Vec<u8>,
}

impl LineSplitter {
    pub fn push(&mut self, bytes: &[u8], mut emit: impl FnMut(String)) {
        for &b in bytes {
            if b == b'\r' || b == b'\n' {
                self.flush(&mut emit);
            } else {
                self.buf.push(b);
            }
        }
    }

    pub fn flush(&mut self, emit: &mut impl FnMut(String)) {
        if !self.buf.is_empty() {
            let line = String::from_utf8_lossy(&self.buf).into_owned();
            self.buf.clear();
            if !line.trim().is_empty() {
                emit(line);
            }
        }
    }
}

async fn pump(mut reader: impl AsyncRead + Unpin, tx: tokio::sync::mpsc::UnboundedSender<String>) {
    let mut splitter = LineSplitter::default();
    let mut chunk = [0u8; 4096];
    loop {
        match reader.read(&mut chunk).await {
            Ok(0) | Err(_) => break,
            Ok(n) => splitter.push(&chunk[..n], |l| {
                let _ = tx.send(l);
            }),
        }
    }
    splitter.flush(&mut |l| {
        let _ = tx.send(l);
    });
}

/// Führt einen lang laufenden Befehl aus und meldet jede Ausgabezeile.
/// Wird `cancel` ausgelöst, wird der Prozess beendet.
pub async fn run_streaming(
    spec: &CommandSpec,
    mut on_line: impl FnMut(&str),
    mut cancel: oneshot::Receiver<()>,
) -> Result<StreamResult, CoreError> {
    let mut child = command(spec).spawn()?;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    if let Some(out) = child.stdout.take() {
        tokio::spawn(pump(out, tx.clone()));
    }
    if let Some(err) = child.stderr.take() {
        tokio::spawn(pump(err, tx.clone()));
    }
    drop(tx);

    let mut tail: Vec<String> = Vec::new();
    let mut remember = |line: String, on_line: &mut dyn FnMut(&str)| {
        on_line(&line);
        tail.push(line);
        if tail.len() > TAIL_LINES {
            tail.remove(0);
        }
    };

    let code = loop {
        tokio::select! {
            Some(line) = rx.recv() => remember(line, &mut on_line),
            status = child.wait() => {
                // Restliche Ausgabe noch einsammeln.
                while let Ok(line) = rx.try_recv() {
                    remember(line, &mut on_line);
                }
                break Some(status?.code().unwrap_or(-1));
            }
            _ = &mut cancel => {
                let _ = child.kill().await;
                break None;
            }
        }
    };
    Ok(StreamResult { code, tail })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitter_handles_cr_and_partial_chunks() {
        let mut s = LineSplitter::default();
        let mut lines = Vec::new();
        s.push(b"  10%\r  20", |l| lines.push(l));
        s.push(b"%\r\nFertig", |l| lines.push(l));
        s.flush(&mut |l| lines.push(l));
        assert_eq!(lines, vec!["  10%", "  20%", "Fertig"]);
    }

    #[test]
    fn splitter_keeps_utf8_across_chunks() {
        let mut s = LineSplitter::default();
        let mut lines = Vec::new();
        let bytes = "Überprüft\n".as_bytes();
        s.push(&bytes[..1], |l| lines.push(l));
        s.push(&bytes[1..], |l| lines.push(l));
        assert_eq!(lines, vec!["Überprüft"]);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn streams_and_reports_exit_code() {
        let spec = CommandSpec::new("sh", ["-c", "printf 'a\\rb\\n'; exit 3"]);
        let (_tx, rx) = oneshot::channel();
        let mut seen = Vec::new();
        let r = run_streaming(&spec, |l| seen.push(l.to_string()), rx)
            .await
            .unwrap();
        assert_eq!(r.code, Some(3));
        assert_eq!(seen, vec!["a", "b"]);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn cancel_kills_process() {
        let spec = CommandSpec::new("sh", ["-c", "sleep 30"]);
        let (tx, rx) = oneshot::channel();
        tx.send(()).unwrap();
        let r = run_streaming(&spec, |_| {}, rx).await.unwrap();
        assert_eq!(r.code, None);
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn runs_hidden_command_on_windows() {
        let spec = CommandSpec::new("cmd.exe", ["/C", "echo hallo"]);
        let out = run(&spec, Duration::from_secs(10)).await.unwrap();
        assert_eq!(out.code, 0);
        assert!(out.stdout.contains("hallo"));
    }
}
