use leptos::prelude::*;

/// Pulsierender Platzhalter für Lade-Zustände.
#[component]
pub fn Skeleton(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    view! { <div data-slot="skeleton" class=move || format!("animate-pulse rounded-md bg-muted {}", class.get().unwrap_or_default())></div> }
}

/// Kleiner Lade-Kreisel (ersetzt `<Loader2 className="animate-spin" />`-Varianten).
#[component]
pub fn Spinner(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    view! { <super::Icon name="Loader2" class=Signal::derive(move || format!("animate-spin {}", class.get().unwrap_or_else(|| "size-4".into())))/> }
}

/// Einheitliche Ladeanzeige: Kreisel plus kurzer Text ("Lade…" oder genauer).
#[component]
pub fn Loading(#[prop(into, optional)] text: Option<String>, #[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let text = text.unwrap_or_else(|| "Lade…".into());
    view! {
        <div
            role="status"
            class=move || format!("flex items-center gap-2 text-sm text-muted-foreground {}", class.get().unwrap_or_default())
        >
            <Spinner class="size-4"/>
            <span>{text.clone()}</span>
        </div>
    }
}
