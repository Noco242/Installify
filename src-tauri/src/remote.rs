//! Fernsteuerung über eine Named Pipe – für das Logi-Options+-Plugin und
//! künftige Clients wie einen MCP-Server. Protokoll: [`appcore::remote`].
//!
//! Zusätzlich schreibt Installify beim Start `remote.json` in seinen lokalen
//! Datenordner (`%LOCALAPPDATA%\de.noahbeck.installify\`). Darin stehen Pipe-Name
//! und Pfad der Exe, damit ein Client Installify auch starten kann, wenn es nicht
//! läuft (`installify.exe --install-updates` usw.).

use crate::background;
use crate::state::AppState;
use appcore::remote::{Method, PROTOCOL_VERSION};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

/// Name des Windows-Benutzers, für den die Pipe gilt.
pub fn pipe_name() -> String {
    let user = std::env::var("USERNAME").unwrap_or_else(|_| "user".into());
    appcore::remote::pipe_name(&user)
}

/// Führt eine Methode aus – gemeinsamer Weg für Pipe und Kommandozeile.
pub async fn perform(app: &AppHandle, method: Method) -> Result<Value, String> {
    match method {
        Method::Ping => Ok(json!({
            "app": "installify",
            "version": app.package_info().version.to_string(),
            "protocol": PROTOCOL_VERSION,
        })),
        Method::Show => {
            background::show_main(app);
            Ok(Value::Null)
        }
        Method::Status => Ok(status(app)),
        Method::CheckUpdates => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move { background::check_now(&app).await });
            Ok(json!({ "started": true }))
        }
        Method::InstallUpdates => {
            // Noch nie geprüft (z. B. direkt nach dem Start)? Dann erst suchen.
            let empty = app.state::<AppState>().upgrades.lock().unwrap().is_empty();
            if empty {
                background::check_now(app).await;
            }
            Ok(json!({ "queued": background::install_all_updates(app) }))
        }
        // Das Abonnieren selbst erledigt die Verbindung.
        Method::Subscribe => Ok(Value::Null),
    }
}

fn status(app: &AppHandle) -> Value {
    let state = app.state::<AppState>();
    let jobs = state.queue.lock().unwrap().snapshot();
    let running = jobs
        .iter()
        .find(|j| j.status == appcore::queue::JobStatus::Running)
        .map(|j| j.name.clone());
    let queued = jobs
        .iter()
        .filter(|j| j.status == appcore::queue::JobStatus::Queued)
        .count();
    let updates = state.upgrades.lock().unwrap().len();
    json!({
        "running": running,
        "queued": queued,
        "updates": updates,
        "elevated": state.elevated,
    })
}

/// Schreibt `remote.json`, damit Clients Pipe und Exe finden.
pub fn write_discovery_file(app: &AppHandle) {
    let Ok(dir) = app.path().app_local_data_dir() else {
        return;
    };
    let exe = std::env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let info = json!({
        "protocol": PROTOCOL_VERSION,
        "pipe": pipe_name(),
        "exe": exe,
        "version": app.package_info().version.to_string(),
    });
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(
        dir.join("remote.json"),
        serde_json::to_string_pretty(&info).unwrap_or_default(),
    );
}

#[cfg(windows)]
pub fn start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        if let Err(e) = pipe::serve(app).await {
            eprintln!("Fernsteuerung nicht verfügbar: {e}");
        }
    });
}

#[cfg(not(windows))]
pub fn start(_app: AppHandle) {}

#[cfg(windows)]
mod pipe {
    use super::{perform, pipe_name};
    use crate::state::AppState;
    use appcore::remote::{Event, Method, Response, parse_request};
    use serde_json::Value;
    use std::io;
    use std::time::Duration;
    use tauri::{AppHandle, Manager};
    use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
    use tokio::sync::broadcast;

    pub async fn serve(app: AppHandle) -> io::Result<()> {
        let name = pipe_name();
        let security = OwnerOnly::new()?;
        // Die erste Instanz muss neu sein: Hält schon jemand den Namen, ist das
        // eine zweite Installify-Instanz oder ein fremdes Programm – dann nicht.
        let mut server = security.create(&name, true)?;
        loop {
            if let Err(e) = server.connect().await {
                eprintln!("Pipe-Verbindung fehlgeschlagen: {e}");
                tokio::time::sleep(Duration::from_millis(200)).await;
                server = security.create(&name, false)?;
                continue;
            }
            let client = server;
            // Gleich die nächste Instanz anlegen, damit Clients nicht warten müssen.
            server = security.create(&name, false)?;
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let events = app.state::<AppState>().events.clone();
                let _ = handle_client(client, &events, |method| {
                    let app = app.clone();
                    async move { perform(&app, method).await }
                })
                .await;
            });
        }
    }

    async fn next_event(rx: &mut Option<broadcast::Receiver<Event>>) -> Option<Event> {
        let Some(rx) = rx else {
            return std::future::pending().await;
        };
        loop {
            match rx.recv().await {
                Ok(e) => return Some(e),
                // Zu langsam gelesen: alte Ereignisse verwerfen, weitermachen.
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    }

    /// Bedient eine Verbindung: Anfragen beantworten, nach `subscribe` zusätzlich
    /// Ereignisse weiterreichen. `run` führt eine Methode aus.
    async fn handle_client<S, F, Fut>(
        stream: S,
        source: &broadcast::Sender<Event>,
        mut run: F,
    ) -> io::Result<()>
    where
        S: AsyncRead + AsyncWrite,
        F: FnMut(Method) -> Fut,
        Fut: Future<Output = Result<Value, String>>,
    {
        let (read, mut write) = tokio::io::split(stream);
        let mut lines = BufReader::new(read).lines();
        let mut events: Option<broadcast::Receiver<Event>> = None;
        loop {
            tokio::select! {
                line = lines.next_line() => {
                    let Some(line) = line? else { return Ok(()) };
                    if line.trim().is_empty() {
                        continue;
                    }
                    let response = match parse_request(&line) {
                        Err(r) => r,
                        Ok(req) => {
                            if req.method == Method::Subscribe && events.is_none() {
                                events = Some(source.subscribe());
                            }
                            match run(req.method).await {
                                Ok(v) => Response::ok(req.id, v),
                                Err(e) => Response::err(req.id, e),
                            }
                        }
                    };
                    write.write_all(response.to_line().as_bytes()).await?;
                }
                event = next_event(&mut events) => {
                    let Some(event) = event else { return Ok(()) };
                    write.write_all(event.to_line().as_bytes()).await?;
                }
            }
        }
    }

    /// Sicherheitsbeschreibung: Zugriff nur für den eigenen Benutzer und SYSTEM.
    struct OwnerOnly(windows_sys::Win32::Security::PSECURITY_DESCRIPTOR);

    // SAFETY: Der Zeiger gehört nur dieser Struktur und wird nur gelesen.
    unsafe impl Send for OwnerOnly {}
    unsafe impl Sync for OwnerOnly {}

    impl OwnerOnly {
        fn new() -> io::Result<Self> {
            use windows_sys::Win32::Security::Authorization::{
                ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
            };
            let sid = current_user_sid()?;
            // D:P = geschützte DACL; GA = Vollzugriff für Benutzer (SID) und SYSTEM.
            let sddl: Vec<u16> = format!("D:P(A;;GA;;;{sid})(A;;GA;;;SY)")
                .encode_utf16()
                .chain(Some(0))
                .collect();
            let mut sd = std::ptr::null_mut();
            // SAFETY: gültiger, nullterminierter String; Ergebnis wird in Drop freigegeben.
            let ok = unsafe {
                ConvertStringSecurityDescriptorToSecurityDescriptorW(
                    sddl.as_ptr(),
                    SDDL_REVISION_1,
                    &mut sd,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(Self(sd))
        }

        fn create(&self, name: &str, first: bool) -> io::Result<NamedPipeServer> {
            use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
            let mut attrs = SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: self.0,
                bInheritHandle: 0,
            };
            // SAFETY: `attrs` und die Beschreibung leben während des Aufrufs.
            unsafe {
                ServerOptions::new()
                    .first_pipe_instance(first)
                    .reject_remote_clients(true)
                    .create_with_security_attributes_raw(
                        name,
                        (&mut attrs as *mut SECURITY_ATTRIBUTES).cast(),
                    )
            }
        }
    }

    impl Drop for OwnerOnly {
        fn drop(&mut self) {
            // SAFETY: stammt aus ConvertStringSecurityDescriptorToSecurityDescriptorW.
            unsafe {
                windows_sys::Win32::Foundation::LocalFree(self.0);
            }
        }
    }

    /// SID des Benutzers, unter dem Installify läuft, als Text (S-1-5-21-…).
    fn current_user_sid() -> io::Result<String> {
        use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LocalFree};
        use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
        use windows_sys::Win32::Security::{
            GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser,
        };
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

        // SAFETY: Standardaufrufe mit gültigen Puffern; alles wird wieder freigegeben.
        unsafe {
            let mut token: HANDLE = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return Err(io::Error::last_os_error());
            }
            let mut size = 0u32;
            GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut size);
            // u64-Puffer, damit TOKEN_USER korrekt ausgerichtet ist.
            let mut buf = vec![0u64; (size as usize).div_ceil(8)];
            let ok =
                GetTokenInformation(token, TokenUser, buf.as_mut_ptr().cast(), size, &mut size);
            CloseHandle(token);
            if ok == 0 {
                return Err(io::Error::last_os_error());
            }
            let user = &*(buf.as_ptr() as *const TOKEN_USER);
            let mut text = std::ptr::null_mut();
            if ConvertSidToStringSidW(user.User.Sid, &mut text) == 0 {
                return Err(io::Error::last_os_error());
            }
            let len = (0..).take_while(|&i| *text.add(i) != 0).count();
            let sid = String::from_utf16_lossy(std::slice::from_raw_parts(text, len));
            LocalFree(text.cast());
            Ok(sid)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use serde_json::json;
        use tokio::net::windows::named_pipe::ClientOptions;

        fn test_name(tag: &str) -> String {
            format!(r"\\.\pipe\installify-test-{tag}-{}", std::process::id())
        }

        #[test]
        fn own_user_sid_is_readable() {
            assert!(current_user_sid().unwrap().starts_with("S-1-5-"));
        }

        #[tokio::test]
        async fn second_first_instance_is_refused() {
            let name = test_name("first");
            let security = OwnerOnly::new().unwrap();
            let _server = security.create(&name, true).unwrap();
            assert!(security.create(&name, true).is_err());
            // Weitere Instanzen derselben Pipe sind erlaubt.
            assert!(security.create(&name, false).is_ok());
        }

        #[tokio::test]
        async fn answers_requests_and_forwards_events() {
            let name = test_name("roundtrip");
            let security = OwnerOnly::new().unwrap();
            let server = security.create(&name, true).unwrap();
            let (tx, _) = broadcast::channel(8);
            let source = tx.clone();
            let task = tokio::spawn(async move {
                server.connect().await.unwrap();
                handle_client(server, &source, |m| async move {
                    match m {
                        Method::InstallUpdates => Ok(json!({ "queued": 2 })),
                        Method::Show => Err("kein Fenster".to_string()),
                        _ => Ok(Value::Null),
                    }
                })
                .await
            });

            // Der eigene Benutzer darf sich trotz eingeschränkter DACL verbinden.
            let client = ClientOptions::new().open(&name).unwrap();
            let (read, mut write) = tokio::io::split(client);
            let mut lines = BufReader::new(read).lines();
            let mut ask = async |line: &str| {
                write
                    .write_all(format!("{line}\n").as_bytes())
                    .await
                    .unwrap();
                let answer = lines.next_line().await.unwrap().unwrap();
                serde_json::from_str::<Value>(&answer).unwrap()
            };

            let r = ask(r#"{"id":1,"method":"installUpdates"}"#).await;
            assert_eq!(r, json!({"id":1,"ok":true,"result":{"queued":2}}));
            let r = ask(r#"{"id":2,"method":"show"}"#).await;
            assert_eq!(r, json!({"id":2,"ok":false,"error":"kein Fenster"}));
            let r = ask("Unsinn").await;
            assert_eq!(r["ok"], json!(false));
            let r = ask(r#"{"id":3,"method":"subscribe"}"#).await;
            assert_eq!(r, json!({"id":3,"ok":true,"result":null}));

            tx.send(Event::UpdatesChanged { count: 4 }).unwrap();
            let line = lines.next_line().await.unwrap().unwrap();
            assert_eq!(line, r#"{"event":"updatesChanged","count":4}"#);

            drop(lines);
            drop(write);
            task.await.unwrap().unwrap();
        }
    }
}
