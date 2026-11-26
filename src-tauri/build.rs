// Eigenes Manifest mit requestedExecutionLevel="asInvoker": Ohne diese Angabe hält
// Windows "installify.exe" wegen des Wortes "install" für einen Installer und fordert
// sofort Adminrechte an (Installer-Erkennung). Das Manifest muss reines ASCII sein.
fn main() {
    let windows = tauri_build::WindowsAttributes::new().app_manifest(include_str!("app.manifest"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows))
        .expect("Tauri-Build fehlgeschlagen");
}
