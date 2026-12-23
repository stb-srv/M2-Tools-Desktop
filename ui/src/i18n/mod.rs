//! Texte der Oberfläche, die an mehreren Stellen gebraucht werden
//! (Navigation, Befehlspalette, Dashboard ...). Schlüssel werden mit Punkten
//! adressiert (`t("nav.dashboard")`), Platzhalter als `{{name}}`.
//!
//! Die App ist nur auf Deutsch. Eine englische Übersetzung gab es früher für
//! einen Teil der Texte; sie war nie wählbar und wurde entfernt.

use serde_json::Value;
use std::sync::OnceLock;

/// Früher gespeicherte Sprachwahl, wird beim Start entfernt.
const OLD_STORAGE_KEY: &str = "m2manager-language";

static DE: OnceLock<Value> = OnceLock::new();

fn de() -> &'static Value {
    DE.get_or_init(|| serde_json::from_str(include_str!("de.json")).expect("de.json"))
}

/// Einmal beim Start: alte Sprachwahl aus dem Speicher entfernen.
pub fn init() {
    crate::util::storage::remove(OLD_STORAGE_KEY);
}

fn lookup<'a>(root: &'a Value, key: &str) -> Option<&'a str> {
    let mut cur = root;
    for part in key.split('.') {
        cur = cur.get(part)?;
    }
    cur.as_str()
}

/// Text zu `key`; fehlt er, wird der Schlüssel selbst angezeigt.
pub fn t(key: &str) -> String {
    lookup(de(), key).map(str::to_string).unwrap_or_else(|| key.to_string())
}

/// Wie [`t`], ersetzt zusätzlich `{{name}}`-Platzhalter.
pub fn t_with(key: &str, vars: &[(&str, &str)]) -> String {
    let mut s = t(key);
    for (k, v) in vars {
        s = s.replace(&format!("{{{{{k}}}}}"), v);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fehlender_schluessel_zeigt_den_schluessel() {
        assert_eq!(t("gibt.es.nicht"), "gibt.es.nicht");
    }

    #[test]
    fn platzhalter_werden_ersetzt() {
        assert_eq!(t_with("resourceHistory.range", &[("from", "1"), ("to", "2")]), "1 – 2");
    }
}
