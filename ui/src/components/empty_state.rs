use super::Icon;
use leptos::prelude::*;

/// Einheitliche Anzeige für eine Liste, die noch nichts enthält: Symbol,
/// kurzer Satz und optional ein Hinweis, wie man den ersten Eintrag anlegt.
/// Für "Keine Treffer" in Such- und Trefferlisten reicht weiter eine kurze
/// Textzeile; das hier ist für leere Bereiche, die sonst wie kaputt wirken.
#[component]
pub fn EmptyState(
    icon: &'static str,
    #[prop(into)] title: String,
    #[prop(into, optional)] hint: Option<String>,
    /// Kleinere Variante für schmale Spalten (Seitenlisten).
    #[prop(optional)]
    compact: bool,
) -> impl IntoView {
    let (wrap, circle, size) = if compact {
        ("flex flex-col items-center gap-1.5 px-2 py-4 text-center", "size-8", "size-4")
    } else {
        ("flex flex-col items-center gap-2 px-4 py-8 text-center", "size-10", "size-5")
    };
    view! {
        <div data-slot="empty-state" class=wrap>
            <div class=format!("flex {circle} items-center justify-center rounded-full bg-muted text-muted-foreground")>
                <Icon name=icon class=size/>
            </div>
            <p class="text-sm font-medium">{title}</p>
            {hint.map(|h| view! { <p class="max-w-sm text-xs text-muted-foreground">{h}</p> })}
        </div>
    }
}
