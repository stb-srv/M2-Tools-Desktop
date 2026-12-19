//! Log-Datei für die Fehlersuche: Fehler aus der Oberfläche landen über
//! `log_ui_error` im selben Log wie die des Backends (tauri-plugin-log,
//! Ordner `app_log_dir`, siehe `lib.rs`).

use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

/// Längere Meldungen werden gekürzt, damit ein einzelner Fehler mit riesiger
/// Ausgabe (z. B. Server-Log) die Log-Datei nicht sprengt.
const MAX_MESSAGE_CHARS: usize = 4000;

fn shorten(message: &str) -> String {
    if message.chars().count() <= MAX_MESSAGE_CHARS {
        return message.to_string();
    }
    let cut: String = message.chars().take(MAX_MESSAGE_CHARS).collect();
    format!("{cut} … (gekürzt)")
}

/// Schreibt eine Fehlermeldung der Oberfläche ins Log.
#[tauri::command]
pub fn log_ui_error(context: String, message: String) {
    log::error!(target: "ui", "[{context}] {}", shorten(&message));
}

/// Öffnet den Ordner mit den Log-Dateien im Explorer.
#[tauri::command]
pub fn open_log_dir(app: AppHandle) -> Result<String, String> {
    let dir = app.path().app_log_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Log-Ordner konnte nicht angelegt werden: {e}"))?;
    let shown = dir.display().to_string();
    app.opener().open_path(shown.clone(), None::<&str>).map_err(|e| format!("Log-Ordner konnte nicht geöffnet werden ({shown}): {e}"))?;
    Ok(shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_only_long_messages() {
        assert_eq!(shorten("kurz"), "kurz");
        let long = "ä".repeat(MAX_MESSAGE_CHARS + 10);
        let out = shorten(&long);
        assert!(out.ends_with(" … (gekürzt)"));
        assert_eq!(out.chars().count(), MAX_MESSAGE_CHARS + " … (gekürzt)".chars().count());
    }
}
