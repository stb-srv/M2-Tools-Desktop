//! Selbst-Update über das Tauri-Updater-Plugin (GitHub-Releases, öffentlich,
//! kein Token nötig).

use crate::components::markdown::{Markdown, COMPACT_STYLE};
use crate::components::{Button, ButtonVariant};
use crate::store::update::update_store;
use crate::tauri::{app_version, invoke0, open_url, relaunch, update_check, DownloadEvent, UpdateInfo};
use crate::util::log_error;
use crate::util::release_notes;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// Ausweichweg, wenn die automatische Suche oder Installation scheitert.
const RELEASES_URL: &str = "https://github.com/stb-srv/M2-Tools-Desktop/releases/latest";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Error,
    Available,
}

/// Fortschrittsanzeige wie im alten Frontend: Prozent, wenn die Gesamtgröße
/// bekannt (und > 0) ist, sonst die bisher geladenen Bytes.
pub fn progress_text(downloaded: u64, total: Option<u64>) -> String {
    match total {
        Some(t) if t > 0 => format!("{}%", ((downloaded as f64 / t as f64) * 100.0).round() as i64),
        _ => format!("{downloaded} Bytes"),
    }
}

#[component]
pub fn UpdatesTab() -> impl IntoView {
    let current_version = RwSignal::new(String::new());
    let status = RwSignal::new(UpdateStatus::Idle);
    let error = RwSignal::new(None::<String>);
    // Version + Notizen fürs Anzeigen, das JS-Objekt fürs Installieren.
    let update = RwSignal::new(None::<(String, Option<String>)>);
    let handle = StoredValue::new_local(None::<UpdateInfo>);
    let downloading = RwSignal::new(false);
    let downloaded_bytes = RwSignal::new(0u64);
    let total_bytes = RwSignal::new(None::<u64>);
    let installed = RwSignal::new(false);
    let restarting = RwSignal::new(false);

    spawn_local(async move {
        if let Ok(v) = app_version().await {
            current_version.set(v);
        }
    });

    let run_check = move |_| {
        status.set(UpdateStatus::Checking);
        error.set(None);
        installed.set(false);
        spawn_local(async move {
            match update_check().await {
                Ok(result) => {
                    update.set(result.as_ref().map(|u| (u.version.clone(), u.body.clone())));
                    handle.set_value(result.clone());
                    status.set(if result.is_some() { UpdateStatus::Available } else { UpdateStatus::UpToDate });
                    update_store().set_available(result);
                }
                Err(e) => {
                    log_error("Update-Suche", &e);
                    status.set(UpdateStatus::Error);
                    error.set(Some(e));
                }
            }
        });
    };

    let install_now = move |_| {
        let Some(info) = handle.get_value() else { return };
        downloading.set(true);
        downloaded_bytes.set(0);
        total_bytes.set(None);
        error.set(None);
        spawn_local(async move {
            let res = info
                .download_and_install(move |ev| match ev {
                    DownloadEvent::Started { content_length } => total_bytes.set(content_length),
                    DownloadEvent::Progress { chunk_length } => downloaded_bytes.update(|b| *b += chunk_length),
                    DownloadEvent::Finished => installed.set(true),
                })
                .await;
            match res {
                Ok(()) => installed.set(true),
                Err(e) => {
                    log_error("Update-Installation", &e);
                    installed.set(false);
                    error.set(Some(format!("Installation fehlgeschlagen: {e}")));
                }
            }
            downloading.set(false);
        });
    };

    let restart = move |_| {
        restarting.set(true);
        spawn_local(async move {
            // Klappt der Neustart, endet die App hier. Sonst Knopf wieder
            // freigeben und den Grund zeigen.
            if let Err(e) = relaunch().await {
                log_error("Neustart nach Update", &e);
                restarting.set(false);
                error.set(Some(format!("Neustart fehlgeschlagen: {e}. Bitte die App von Hand schließen und neu öffnen.")));
            }
        });
    };

    view! {
        <div class="space-y-4">
            <section class="space-y-3 rounded-xl border border-border bg-card p-5 shadow-sm">
                <p class="text-sm text-muted-foreground">
                    "Aktuelle Version: "
                    <span class="font-medium text-foreground">
                        {move || {
                            let v = current_version.get();
                            if v.is_empty() { "…".to_string() } else { v }
                        }}
                    </span>
                </p>
                <Button
                    variant=ButtonVariant::Outline
                    on_click=run_check
                    disabled=Signal::derive(move || status.get() == UpdateStatus::Checking || downloading.get())
                >
                    {move || if status.get() == UpdateStatus::Checking { "Suche…" } else { "Nach Updates suchen" }}
                </Button>

                <Show when=move || status.get() == UpdateStatus::UpToDate>
                    <p class="text-sm text-green-600">"Du hast bereits die neueste Version."</p>
                </Show>
                {move || error.get().map(|e| view! {
                    <div class="space-y-2 rounded-md border border-destructive/40 bg-destructive/10 p-3">
                        <p class="text-sm text-destructive">{e}</p>
                        <p class="text-xs text-muted-foreground">
                            "Du kannst die neueste Version auch direkt herunterladen und installieren; deine Einstellungen bleiben erhalten."
                        </p>
                        <Button
                            variant=ButtonVariant::Outline
                            on_click=move |_| spawn_local(async move {
                                if let Err(e) = open_url(RELEASES_URL).await {
                                    error.set(Some(format!("Link konnte nicht geöffnet werden: {e}. Adresse: {RELEASES_URL}")));
                                }
                            })
                        >
                            "Neueste Version manuell herunterladen"
                        </Button>
                    </div>
                })}

                {move || {
                    if status.get() != UpdateStatus::Available || installed.get() {
                        return None;
                    }
                    let (version, body) = update.get()?;
                    Some(view! {
                        <div class="space-y-2 rounded-md border border-blue-500/40 bg-blue-500/10 p-3">
                            <p class="text-sm font-medium">{format!("Update verfügbar: v{version}")}</p>
                            {body.filter(|b| !b.trim().is_empty()).map(|b| view! {
                                <div class="max-h-80 overflow-y-auto rounded-md border border-border bg-card p-3">
                                    <p class="mb-2 text-xs font-medium uppercase tracking-wide text-muted-foreground">"Was ist neu"</p>
                                    <Markdown content=b style=COMPACT_STYLE/>
                                </div>
                            })}
                            {move || {
                                if !downloading.get() {
                                    view! { <Button on_click=install_now>"Jetzt installieren"</Button> }.into_any()
                                } else {
                                    view! {
                                        <p class="text-xs text-muted-foreground">
                                            {move || format!("Lade herunter… {}", progress_text(downloaded_bytes.get(), total_bytes.get()))}
                                        </p>
                                    }
                                    .into_any()
                                }
                            }}
                        </div>
                    })
                }}

                <Show when=move || installed.get()>
                    <div class="space-y-2 rounded-md border border-green-500/40 bg-green-500/10 p-3">
                        <p class="text-sm">"Installiert. Neustart nötig, um die neue Version zu verwenden."</p>
                        <Button on_click=restart disabled=restarting>
                            {move || if restarting.get() { "Starte neu…" } else { "Jetzt neu starten" }}
                        </Button>
                    </div>
                </Show>
            </section>

            <LogSection/>

            <InstalledReleaseNotes current_version=current_version/>
        </div>
    }
}

/// Log-Ordner für die Fehlersuche (tauri-plugin-log, siehe Backend `lib.rs`).
#[component]
fn LogSection() -> impl IntoView {
    let message = RwSignal::new(None::<Result<String, String>>);
    let open = move |_| {
        spawn_local(async move {
            message.set(Some(invoke0::<String>("open_log_dir").await));
        });
    };
    view! {
        <section class="space-y-2 rounded-xl border border-border bg-card p-5 shadow-sm">
            <h3 class="text-sm font-semibold">"Hilfe bei Problemen"</h3>
            <p class="text-sm text-muted-foreground">
                "M2Manager schreibt Fehler und Abstürze in eine Log-Datei. Bei einem Problem kannst du sie öffnen oder weitergeben."
            </p>
            <Button variant=ButtonVariant::Outline on_click=open>"Log-Ordner öffnen"</Button>
            {move || message.get().map(|r| match r {
                Ok(path) => view! { <p class="text-xs text-muted-foreground">{format!("Geöffnet: {path}")}</p> }.into_any(),
                Err(e) => view! { <p class="text-xs text-destructive">{e}</p> }.into_any(),
            })}
        </section>
    }
}

/// Release-Notes der installierten Version und (aufklappbar) aller älteren,
/// aus dem beim Bauen eingebetteten `CHANGELOG.md`.
#[component]
fn InstalledReleaseNotes(current_version: RwSignal<String>) -> impl IntoView {
    let show_history = RwSignal::new(false);
    view! {
        <section class="space-y-3 rounded-xl border border-border bg-card p-5 shadow-sm">
            <h3 class="text-sm font-semibold">
                {move || {
                    let v = current_version.get();
                    if v.is_empty() { "Was ist neu in dieser Version".to_string() } else { format!("Was ist neu in v{v}") }
                }}
            </h3>
            {move || {
                let v = current_version.get();
                if v.is_empty() {
                    return None;
                }
                Some(match release_notes::notes_for(&v) {
                    Some(n) => view! { <Markdown content=n style=COMPACT_STYLE/> }.into_any(),
                    None => view! {
                        <p class="text-sm text-muted-foreground">"Für diese Version sind keine Release-Notes hinterlegt."</p>
                    }
                    .into_any(),
                })
            }}
            <Button variant=ButtonVariant::Outline on_click=move |_| show_history.update(|s| *s = !*s)>
                {move || if show_history.get() { "Frühere Versionen ausblenden" } else { "Frühere Versionen anzeigen" }}
            </Button>
            <Show when=move || show_history.get()>
                {move || {
                    let current = current_version.get();
                    let older: Vec<_> = release_notes::sections()
                        .iter()
                        .filter(|s| s.version != current && crate::util::changelog::version_key(&s.version).is_some())
                        .collect();
                    view! {
                        <div class="max-h-[32rem] overflow-y-auto border-t border-border pt-3">
                            <Markdown content=crate::util::changelog::render(&older) style=COMPACT_STYLE/>
                        </div>
                    }
                }}
            </Show>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::progress_text;

    #[test]
    fn progress() {
        assert_eq!(progress_text(50, Some(200)), "25%");
        assert_eq!(progress_text(50, Some(0)), "50 Bytes");
        assert_eq!(progress_text(1234, None), "1234 Bytes");
    }
}
