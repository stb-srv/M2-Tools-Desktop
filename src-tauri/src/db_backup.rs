// Automatisierte Datenbank-Backups: runs `mysqldump`/`mysql` on the remote
// server over the existing SSH connection, reusing the same MySQL
// host/port/username/password already configured for this app's own DB
// connection (see settings.rs / credentials.rs) - the assumption that those
// credentials are also valid *from the server itself* wasn't verified
// against a live setup, but is true whenever the DB and game server are
// colocated (the common case for this kind of hosting), and the user can
// still just use "localhost" as the MySQL host if so.

/// Escapes a string for safe embedding inside a single-quoted POSIX shell
/// argument (`'...'`) - standard technique: close the quote, emit an escaped
/// literal quote, reopen the quote. Used instead of trusting the password
/// (or any other value) to contain no shell metacharacters.
pub fn shell_single_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Wie der Befehl auf dem Server läuft: Das Skript wird an `sh -c`
/// übergeben (die Login-Shell des Servers kann auch csh sein). Das Passwort
/// steht NICHT im Befehlstext, sondern kommt als erste Zeile über stdin
/// (`password_stdin`): Der Befehlstext ist auf dem Server während der ganzen
/// Laufzeit per `ps` sichtbar, stdin nicht.
pub fn wrap_sh(script: &str) -> String {
    format!("sh -c {}", shell_single_quote(script))
}

/// Erste Zeile für stdin des Backup-/Restore-Befehls. Ein Zeilenumbruch im
/// Passwort würde die Übergabe abschneiden.
pub fn password_stdin(password: &str) -> Result<Vec<u8>, String> {
    if password.contains(['\n', '\r']) {
        return Err("Das MySQL-Passwort enthält einen Zeilenumbruch und kann nicht übergeben werden.".to_string());
    }
    Ok(format!("{password}\n").into_bytes())
}

const READ_PASSWORD: &str = "IFS= read -r MYSQL_PWD || exit 1; export MYSQL_PWD";

/// Regex (grep -E) für Dateinamen, die diese App selbst als Backup angelegt
/// hat. Nur solche werden beim Aufräumen gelöscht, nie fremde Dateien.
const OWN_BACKUP_PATTERN: &str = r"^m2manager_backup_[0-9]{8}_[0-9]{6}(_[a-z_]+)?\.sql(\.gz)?$";

/// Standard für "so viele eigene Backups behalten".
pub const DEFAULT_KEEP: u32 = 10;

/// Skript für ein Backup. Der Dump landet erst in einer `.part`-Datei und
/// wird nur bei Erfolg komprimiert und unter dem endgültigen Namen abgelegt;
/// bricht etwas ab, werden die Reste gelöscht. Vorher konnte ein
/// abgebrochener Dump als halbe Datei in der Liste stehen und
/// wiederhergestellt werden. `keep` = so viele eigene Backups behalten
/// (neueste zuerst), `None` oder 0 = nichts löschen.
pub fn build_dump_script(
    host: &str,
    port: u16,
    username: &str,
    databases: &[String],
    backup_dir: &str,
    filename: &str,
    keep: Option<u32>,
) -> String {
    let db_args = databases.iter().map(|d| shell_single_quote(d)).collect::<Vec<_>>().join(" ");
    let dir = backup_dir.trim_end_matches('/');
    let qdir = shell_single_quote(dir);
    let final_path = shell_single_quote(&format!("{dir}/{filename}"));
    let gz_part = shell_single_quote(&format!("{dir}/{filename}.part"));
    let sql_part = shell_single_quote(&format!("{dir}/{}.part", filename.trim_end_matches(".gz")));
    let host = shell_single_quote(host);
    let user = shell_single_quote(username);
    let mut script = format!(
        "{READ_PASSWORD}; mkdir -p {qdir} || exit 1; \
         if mysqldump -h {host} -P {port} -u {user} --databases {db_args} > {sql_part} \
         && gzip -c {sql_part} > {gz_part} && mv -f {gz_part} {final_path}; \
         then rm -f {sql_part}; else rm -f {sql_part} {gz_part}; exit 1; fi"
    );
    if let Some(keep) = keep.filter(|k| *k > 0) {
        let start = keep + 1;
        script.push_str(&format!(
            "; ls -1 {qdir} | grep -E '{OWN_BACKUP_PATTERN}' | sort -r | tail -n +{start} \
             | while IFS= read -r x; do rm -f -- {qdir}/\"$x\"; done"
        ));
    }
    script.push_str("; exit 0");
    script
}

/// Skript für eine Wiederherstellung. `.gz`-Backups werden vorher auf
/// Beschädigung geprüft, damit kein halber Dump eingespielt wird.
pub fn build_restore_script(host: &str, port: u16, username: &str, backup_path: &str) -> String {
    let path = shell_single_quote(backup_path);
    let mysql = format!("mysql -h {} -P {port} -u {}", shell_single_quote(host), shell_single_quote(username));
    if backup_path.ends_with(".gz") {
        format!(
            "{READ_PASSWORD}; gzip -t {path} || {{ echo 'Die Backup-Datei ist beschädigt (gzip-Prüfung fehlgeschlagen).' >&2; exit 1; }}; \
             gzip -dc {path} | {mysql}"
        )
    } else {
        format!("{READ_PASSWORD}; {mysql} < {path}")
    }
}

pub fn backup_filename(now: chrono::DateTime<chrono::Local>) -> String {
    format!("m2manager_backup_{}.sql.gz", now.format("%Y%m%d_%H%M%S"))
}

/// Sicherung, die automatisch vor einer Wiederherstellung entsteht.
pub fn safety_backup_filename(now: chrono::DateTime<chrono::Local>) -> String {
    format!("m2manager_backup_{}_vor_wiederherstellung.sql.gz", now.format("%Y%m%d_%H%M%S"))
}

/// Splits the configured/default database list into ones that actually exist
/// on the server and ones that don't. Real bug hit live: the hardcoded
/// default guessed a `website` database that isn't present on every server,
/// and `mysqldump --databases` aborts the *entire* dump the moment even one
/// named database is missing - checking against the real live list first
/// (via `db::explorer::list_databases`) means a stale/wrong name only drops
/// that one database instead of failing the whole backup.
pub fn split_existing_databases(configured: &[String], real: &[String]) -> (Vec<String>, Vec<String>) {
    let mut existing = Vec::new();
    let mut missing = Vec::new();
    for db in configured {
        if real.iter().any(|r| r == db) {
            existing.push(db.clone());
        } else {
            missing.push(db.clone());
        }
    }
    (existing, missing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn escapes_embedded_single_quotes() {
        assert_eq!(shell_single_quote("it's"), r"'it'\''s'");
        assert_eq!(shell_single_quote("plain"), "'plain'");
    }

    #[test]
    fn dump_script_keeps_password_out_and_writes_atomically() {
        let script = build_dump_script(
            "localhost",
            3306,
            "root",
            &["account".to_string(), "player".to_string()],
            "/home/game/backups/",
            "m2manager_backup_20260101_000000.sql.gz",
            None,
        );
        assert!(script.starts_with("IFS= read -r MYSQL_PWD || exit 1; export MYSQL_PWD; mkdir -p '/home/game/backups' || exit 1;"));
        assert!(script.contains(
            "mysqldump -h 'localhost' -P 3306 -u 'root' --databases 'account' 'player' > '/home/game/backups/m2manager_backup_20260101_000000.sql.part'"
        ));
        assert!(script.contains(
            "mv -f '/home/game/backups/m2manager_backup_20260101_000000.sql.gz.part' '/home/game/backups/m2manager_backup_20260101_000000.sql.gz'"
        ));
        assert!(script.contains(
            "else rm -f '/home/game/backups/m2manager_backup_20260101_000000.sql.part' '/home/game/backups/m2manager_backup_20260101_000000.sql.gz.part'; exit 1; fi"
        ));
        assert!(!script.contains("grep"), "ohne keep wird nichts gelöscht");
        assert!(script.ends_with("; exit 0"));
    }

    #[test]
    fn dump_script_prunes_only_own_backups() {
        let script = build_dump_script("h", 3306, "u", &["player".to_string()], "/b", "f.sql.gz", Some(10));
        assert!(
            script.contains(r"ls -1 '/b' | grep -E '^m2manager_backup_[0-9]{8}_[0-9]{6}(_[a-z_]+)?\.sql(\.gz)?$' | sort -r | tail -n +11")
        );
        assert!(script.contains(r#"rm -f -- '/b'/"$x""#));
        let no_prune = build_dump_script("h", 3306, "u", &["player".to_string()], "/b", "f.sql.gz", Some(0));
        assert!(!no_prune.contains("grep"));
    }

    #[test]
    fn restore_script_checks_gzip_and_reads_password_from_stdin() {
        let gz = build_restore_script("localhost", 3306, "root", "/b/x.sql.gz");
        assert!(gz.starts_with("IFS= read -r MYSQL_PWD"));
        assert!(gz.contains("gzip -t '/b/x.sql.gz' ||"));
        assert!(gz.ends_with("gzip -dc '/b/x.sql.gz' | mysql -h 'localhost' -P 3306 -u 'root'"));
        let plain = build_restore_script("localhost", 3306, "root", "/b/x.sql");
        assert!(plain.ends_with("mysql -h 'localhost' -P 3306 -u 'root' < '/b/x.sql'"));
    }

    #[test]
    fn password_goes_to_stdin_and_rejects_newlines() {
        assert_eq!(password_stdin("p'w").unwrap(), b"p'w\n".to_vec());
        assert!(password_stdin("a\nb").is_err());
    }

    #[test]
    fn wraps_script_for_sh() {
        assert_eq!(wrap_sh("echo 'x'"), r"sh -c 'echo '\''x'\'''");
    }

    #[test]
    fn backup_filename_uses_timestamp() {
        let dt = chrono::Local.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
        assert_eq!(backup_filename(dt), "m2manager_backup_20260102_030405.sql.gz");
        assert_eq!(safety_backup_filename(dt), "m2manager_backup_20260102_030405_vor_wiederherstellung.sql.gz");
    }

    /// Führt die Skripte wirklich in `sh` aus, mit Ersatz-Programmen für
    /// mysqldump/mysql. Unter Windows (so laufen die Rust-Tests in der CI)
    /// über die `sh` von Git for Windows. Fehlt sie lokal, wird der Test
    /// übersprungen; in der CI (`CI` gesetzt) schlägt er dann fehl.
    mod shell {
        use super::super::*;
        use std::io::Write;
        use std::path::{Path, PathBuf};
        use std::process::{Command, Stdio};

        #[cfg(unix)]
        fn find_sh() -> Option<PathBuf> {
            Some(PathBuf::from("sh"))
        }

        #[cfg(windows)]
        fn find_sh() -> Option<PathBuf> {
            // bin\sh.exe richtet PATH für die Git-Werkzeuge (gzip, grep, sort ...) ein.
            let root = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
            Some(PathBuf::from(root).join(r"Git\bin\sh.exe")).filter(|p| p.exists())
        }

        /// `false` = kein sh vorhanden, Test überspringen (nur lokal erlaubt).
        fn sh_available() -> bool {
            if find_sh().is_some() {
                return true;
            }
            assert!(std::env::var_os("CI").is_none(), "In der CI muss sh verfügbar sein (Git for Windows).");
            eprintln!("sh nicht gefunden, Shell-Test übersprungen");
            false
        }

        /// Pfad so, wie ihn sh versteht (unter Windows mit `/`).
        fn p(path: &Path) -> String {
            path.display().to_string().replace('\\', "/")
        }

        fn scratch(name: &str) -> PathBuf {
            let dir = std::env::temp_dir().join(format!("m2m_dbbackup_{name}"));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("bin")).unwrap();
            std::fs::create_dir_all(dir.join("backups")).unwrap();
            // mysqldump: schreibt das Passwort aus der Umgebung, bei FAIL halbe Ausgabe + Fehler.
            stub(&dir, "mysqldump", r#"printf 'DUMP pw=%s\n' "$MYSQL_PWD"; if [ -n "$FAIL" ]; then echo kaputt >&2; exit 2; fi"#);
            // mysql: legt ab, was es auf stdin bekommt.
            stub(&dir, "mysql", r#"cat > "$RESTORED"; printf 'pw=%s\n' "$MYSQL_PWD" >> "$RESTORED""#);
            dir
        }

        fn stub(dir: &Path, name: &str, body: &str) {
            let path = dir.join("bin").join(name);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
        }

        fn command(dir: &Path, script: &str, fail: bool) -> Command {
            let mut paths = vec![dir.join("bin")];
            paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
            let mut cmd = Command::new(find_sh().expect("vorher mit sh_available() geprüft"));
            cmd.arg("-c")
                .arg(script)
                .env("PATH", std::env::join_paths(paths).unwrap())
                .env("RESTORED", p(&dir.join("restored.txt")))
                .env("FAIL", if fail { "1" } else { "" });
            cmd
        }

        fn run(dir: &Path, script: &str, fail: bool) -> bool {
            let mut child = command(dir, script, fail).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
            child.stdin.take().unwrap().write_all(&password_stdin("ge'heim x").unwrap()).unwrap();
            child.wait().unwrap().success()
        }

        fn names(dir: &Path) -> Vec<String> {
            let mut v: Vec<String> =
                std::fs::read_dir(dir.join("backups")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
            v.sort();
            v
        }

        fn dump(dir: &Path, filename: &str, keep: Option<u32>) -> String {
            build_dump_script("h", 3306, "u", &["player".to_string()], &p(&dir.join("backups")), filename, keep)
        }

        #[test]
        fn successful_dump_is_compressed_and_complete() {
            if !sh_available() {
                return;
            }
            let dir = scratch("ok");
            assert!(run(&dir, &dump(&dir, "m2manager_backup_20260101_000000.sql.gz", None), false));
            assert_eq!(names(&dir), vec!["m2manager_backup_20260101_000000.sql.gz"]);
            let file = p(&dir.join("backups/m2manager_backup_20260101_000000.sql.gz"));
            let out = command(&dir, &format!("gzip -dc {}", shell_single_quote(&file)), false).output().unwrap();
            assert_eq!(String::from_utf8_lossy(&out.stdout), "DUMP pw=ge'heim x\n");
        }

        #[test]
        fn failed_dump_leaves_nothing_behind() {
            if !sh_available() {
                return;
            }
            let dir = scratch("fail");
            assert!(!run(&dir, &dump(&dir, "m2manager_backup_20260101_000000.sql.gz", Some(3)), true));
            assert!(names(&dir).is_empty(), "keine halbe Datei: {:?}", names(&dir));
        }

        #[test]
        fn prunes_old_own_backups_but_never_foreign_files() {
            if !sh_available() {
                return;
            }
            let dir = scratch("prune");
            for i in 1..=5 {
                std::fs::write(dir.join(format!("backups/m2manager_backup_2026010{i}_000000.sql")), "alt").unwrap();
            }
            std::fs::write(dir.join("backups/m2manager_backup_20260102_000000_vor_wiederherstellung.sql.gz"), "alt").unwrap();
            std::fs::write(dir.join("backups/eigener_dump.sql"), "fremd").unwrap();
            assert!(run(&dir, &dump(&dir, "m2manager_backup_20260109_000000.sql.gz", Some(3)), false));
            assert_eq!(
                names(&dir),
                vec![
                    "eigener_dump.sql",
                    "m2manager_backup_20260104_000000.sql",
                    "m2manager_backup_20260105_000000.sql",
                    "m2manager_backup_20260109_000000.sql.gz",
                ]
            );
        }

        #[test]
        fn restores_gzip_and_rejects_corrupt_files() {
            if !sh_available() {
                return;
            }
            let dir = scratch("restore");
            assert!(run(&dir, &dump(&dir, "m2manager_backup_20260101_000000.sql.gz", None), false));
            let good = p(&dir.join("backups/m2manager_backup_20260101_000000.sql.gz"));
            assert!(run(&dir, &build_restore_script("h", 3306, "u", &good), false));
            assert_eq!(std::fs::read_to_string(dir.join("restored.txt")).unwrap(), "DUMP pw=ge'heim x\npw=ge'heim x\n");

            let _ = std::fs::remove_file(dir.join("restored.txt"));
            let broken = dir.join("backups/kaputt.sql.gz");
            std::fs::write(&broken, "keine gzip-datei").unwrap();
            assert!(!run(&dir, &build_restore_script("h", 3306, "u", &p(&broken)), false));
            assert!(!dir.join("restored.txt").exists(), "beschädigtes Backup darf nicht eingespielt werden");
        }
    }

    #[test]
    fn split_existing_databases_drops_only_the_missing_ones() {
        let configured = vec!["account".to_string(), "player".to_string(), "website".to_string()];
        let real = vec!["account".to_string(), "player".to_string(), "common".to_string()];
        let (existing, missing) = split_existing_databases(&configured, &real);
        assert_eq!(existing, vec!["account".to_string(), "player".to_string()]);
        assert_eq!(missing, vec!["website".to_string()]);
    }

    #[test]
    fn split_existing_databases_all_present() {
        let configured = vec!["account".to_string()];
        let real = vec!["account".to_string(), "player".to_string()];
        let (existing, missing) = split_existing_databases(&configured, &real);
        assert_eq!(existing, configured);
        assert!(missing.is_empty());
    }

    #[test]
    fn split_existing_databases_none_present() {
        let configured = vec!["ghost".to_string()];
        let real = vec!["account".to_string()];
        let (existing, missing) = split_existing_databases(&configured, &real);
        assert!(existing.is_empty());
        assert_eq!(missing, configured);
    }
}
