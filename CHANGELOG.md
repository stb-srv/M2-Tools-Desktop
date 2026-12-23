# Changelog

Alle nennenswerten Änderungen an M2Manager werden hier dokumentiert. Format
angelehnt an [Keep a Changelog](https://keepachangelog.com/), Versionierung
nach [SemVer](https://semver.org/) (`MAJOR.MINOR.PATCH`, solange < 1.0 gilt
`MINOR` für neue Features, `PATCH` für reine Fixes). Für die vollständige
Feature-Historie mit allen Details siehe `docs/archiv/STATUS.md`.

## [1.0.5] - 2026-12-23

### Hinzugefügt

- **Handbuch: item_proto-Referenz**: Neue Seite unter „Items & Ausrüstung“ mit allen Typen, Subtypen, Flags, Boni (mit Zahlen-IDs der Datenbank), Value-Belegungen und einem durchgerechneten Beispiel (Waffe Vnum 21970).
- **DB-Backups: alte Backups automatisch löschen**: Unter Datenbank-Backups › „Behalten“ wählst du, wie viele Backups bleiben (Standard: die letzten 10). Ältere von M2Manager angelegte Backups werden nach jedem neuen Backup gelöscht, andere Dateien im Ordner bleiben unberührt. So läuft die Festplatte des Servers durch geplante Backups nicht mehr voll.
- **DB-Backups: Sicherung vor dem Wiederherstellen**: Vor jeder Wiederherstellung sichert M2Manager den aktuellen Stand der Datenbanken (Eintrag „vor Wiederherstellung“). Damit lässt sich eine versehentliche Wiederherstellung rückgängig machen. Scheitert diese Sicherung, wird nichts wiederhergestellt.
- **Log-Datei für die Fehlersuche**: M2Manager schreibt Fehler und Abstürze in eine Log-Datei. Unter Einstellungen › Updates › „Hilfe bei Problemen“ öffnet „Log-Ordner öffnen“ den Ordner.

### Geändert

- **DB-Backups werden komprimiert**: Neue Backups werden als `.sql.gz` gespeichert und brauchen deutlich weniger Platz. Ältere `.sql`-Backups lassen sich weiter wiederherstellen.
- **Aktivitätsprotokoll bleibt schlank**: Einträge, die älter als ein Jahr sind, werden gelöscht, höchstens 20.000 Einträge bleiben erhalten.
- **Einheitlichere Oberfläche**: Erfolgs- und Warnmeldungen haben überall dieselben Farben und sind im hellen Design besser lesbar. Leere Listen (z. B. Backups, Nachrichten, Server-Profile) zeigen jetzt ein Symbol und einen Hinweis, wie man den ersten Eintrag anlegt. Ladeanzeigen haben überall einen Kreisel. Einstellungen und Mob Drop Editor haben denselben Seitenkopf wie die übrigen Module.

### Behoben

- **DB-Backups: kein halbes Backup mehr nach einem Abbruch**: Bricht ein Backup ab (Verbindung weg, Festplatte voll), bleibt keine unvollständige Datei mehr zurück, die wie ein gutes Backup in der Liste stand. Beschädigte Backups werden vor dem Wiederherstellen erkannt und nicht eingespielt.
- **DB-Backups: Passwort auf dem Server nicht mehr sichtbar**: Beim Sichern und Wiederherstellen stand das MySQL-Passwort im Befehl und war für andere Benutzer auf dem Server sichtbar. Es wird jetzt verdeckt übergeben.
- **Updates: Fehler beim Installieren werden angezeigt**: Scheiterte der Download oder die Prüfung eines Updates, kam bisher keine Meldung. Jetzt steht der Grund unter Einstellungen › Updates, zusammen mit einem Knopf „Neueste Version manuell herunterladen“. Auch ein gescheiterter Neustart nach dem Update wird gemeldet.
- **Sicherheitsupdate**: Eine Bibliothek für SSH-Schlüssel (`p521`) ist auf eine Version ohne bekannte Sicherheitslücke aktualisiert. Das Verhalten der App ändert sich dadurch nicht.
- **Symbol-Buttons beschriftet**: Rund 50 Buttons, die nur aus einem Symbol bestehen (Blättern, Löschen, Schließen, Neu laden …), zeigen jetzt beim Darüberfahren, was sie tun, und werden von Screenreadern vorgelesen.

### Entwicklung

- Release-Pipeline: Das GitHub-Release bleibt ein Entwurf, bis `updater/latest.json` erzeugt ist, und wird erst dann veröffentlicht.
- Neuer Workflow „Update-Wächter“: prüft nach jedem Release und täglich, ob `updater/latest.json` auf master zum neuesten Release passt, repariert die Datei sonst selbst und prüft Signaturen und Installer-Links.
- `ssh::run_command_with_stdin` (Eingabe an Server-Befehle), Backup-Skripte laufen über `sh -c`; Shell-Tests mit Ersatz-`mysqldump`/`mysql` (unter Windows über die `sh` von Git for Windows, in der CI Pflicht).
- `tauri-plugin-log` (Log-Datei, 2 MB, 5 Dateien), Panic-Hook, Commands `log_ui_error`/`open_log_dir`; `toast::error` schreibt mit ins Log.
- Suchlogik in `commands/item_usage.rs` in testbare Funktionen ausgelagert; neue Tests für `item_usage`, `drop_check`, `db/shop`.
- Neuer Workflow „Branches aufräumen“: löscht wöchentlich gemergte Branches ohne offenen Pull Request.
- Neue Komponenten `EmptyState` und `Loading`; feste Tailwind-Farben für Status durch `success`/`warning`/`destructive` ersetzt (`--success`/`--warning` im hellen Design abgedunkelt). Nie wählbare englische Übersetzung (`i18n/en.json`) entfernt. `quest_templates.rs` in `quest_templates/{mod,dungeon,multi_step}.rs` aufgeteilt.

## [1.0.4] - 2026-12-07

### Hinzugefügt

- **Codepage einstellbar**: Unter Einstellungen › Client wählst du die Zeichenkodierung der Client-Dateien (`item_list.txt`, `itemdesc.txt` …), unter Einstellungen › Server-Pfade die der Serverdateien (je Server-Profil). Zur Auswahl stehen Windows-1252 (Standard), 1250 (Polnisch/Tschechisch), 1254 (Türkisch), 1251 (Kyrillisch), 1253 (Griechisch), EUC-KR (Koreanisch) und UTF-8.
- **SSH-Server-Schlüssel werden geprüft**: Beim ersten Verbinden merkt sich M2Manager den Fingerprint des Servers. Ändert er sich später, wird die Verbindung abgebrochen und beide Fingerprints werden angezeigt. Gespeicherte Schlüssel stehen unter Einstellungen › Verbindung › „SSH-Server-Schlüssel“ und lassen sich dort vergessen.
- **Rückfrage vor dem Schließen**: Sind irgendwo ungespeicherte Änderungen offen, fragt die App vor dem Schließen des Fensters nach.

### Geändert

- **Oberfläche friert nicht mehr ein**: Schreiben von Icons, Modellen und Listeneinträgen, Proto-Deploy, Bildvorschauen, Einstellungen, Wetter/Broadcast und der Paket-Import (Prüfen, Einspielen, Rückgängig) laufen im Hintergrund; die App bleibt bedienbar.
- **Sonderzeichen werden nicht mehr stillschweigend ersetzt**: Lässt sich ein Zeichen in der eingestellten Codepage nicht speichern, bricht der Vorgang mit einer Meldung ab, die das Zeichen nennt. Die Datei bleibt unverändert.
- **Paket-Import rückgängig machen**: Danach zeigt die App an, ob der Client neu gepackt wurde.
- **Modell-Import**: Warnungen beim Import eines Waffenmodells erscheinen als Hinweis in der Oberfläche.
- **Rückfrage beim Moduswechsel im Item-Importer** und **beim Speichern der Verbindungseinstellungen**, wenn sonst ungespeicherte Änderungen verloren gingen.
- **Dialoge**: Dialoge werden von Screenreadern als Dialog erkannt, der Fokus springt beim Öffnen hinein, bleibt beim Tabben im Dialog und kehrt beim Schließen zurück. Icon-Schaltflächen haben einen Namen für Screenreader; Gruppenliste (Mob-Drops) und Dateiliste (Quest-Builder) sind per Tastatur bedienbar.
- **Item-Icons werden zwischengespeichert**: Icons werden modulübergreifend gemerkt und nach Import, Rückgängig oder Serverwechsel neu geladen.
- **Zeilenenden bleiben erhalten**: `itemdesc.txt` und `translate.lua` behalten beim Speichern ihre Zeilenenden.
- **Paket-Import prüft SQL streng**: Das SQL in Paketen darf nur noch Einträge in die `item_proto` schreiben. Enthält ein Paket etwas anderes (z. B. versteckte Befehle oder Kommentare), bricht der Import vor jeder Änderung mit einer Fehlermeldung ab.
- **Passwörter bleiben verborgen**: In den Verbindungseinstellungen werden gespeicherte Passwörter nicht mehr angezeigt, sondern nur „gespeichert“. Zum Ändern einfach ein neues Passwort eingeben.
- **Sicheres Speichern auf dem Server**: Dateien werden erst als temporäre Datei geschrieben und geprüft, das Backup wird als Kopie angelegt und erst dann ersetzt. Bricht die Verbindung ab, bleibt die Originaldatei unverändert.
- **Zeitlimits bei Server-Zugriffen**: Hängende Dateizugriffe brechen nach 60 Sekunden, hängende Befehle nach 30 Minuten mit einer Meldung ab, statt endlos zu warten. Server-Builds und eigene Befehle sind davon ausgenommen.
- **MySQL-Verbindung verschlüsselt**: Die Verbindung nutzt TLS, wenn der Server es anbietet. Passwörter mit Sonderzeichen wie `@`, `:` oder `#` funktionieren jetzt.
- **Serverwechsel**: Vor dem Wechsel erscheint eine Rückfrage, wenn ungespeicherte Änderungen offen sind. Nach dem Wechsel laden alle Editoren den Stand des neuen Servers.
- **Rückfrage vor dem Verwerfen**: „Neu laden“ in Item-Gruppen, Cube, Broadcast und Mob-Drops sowie „Neues Item“ und „Laden“ im Item Editor fragen bei ungespeicherten Änderungen nach.
- **Drop-Prüfung schneller**: Alle Dateien werden über eine einzige Verbindung gelesen.
- **Item-Übersicht**: Die Suche springt beim Tippen auf Seite 1 zurück und wartet kurz, bis du fertig getippt hast.
- **Sprache**: Die Auswahl „English“ ist ausgeblendet, bis die Übersetzung vollständig ist.
- **Sicherungen von Pack-Archiven**: Pro Ordner bleiben die letzten 5 Sicherungen der `.epk`/`.eix`-Archive erhalten, ältere werden aufgeräumt.

### Behoben

- **Lokale Mob-Drop-Dateien**: Dateien mit Umlauten (Windows-1252 u. a.) lassen sich im Syntax-Check öffnen und werden in ihrer Kodierung zurückgeschrieben.
- **Paket-Import mit Windows-Zeilenenden**: Namen in `itemdesc.txt` mit CRLF-Zeilenenden werden korrekt ersetzt, ohne verwaiste Zeilenendzeichen.
- **3D-Viewer in der installierten App**: Der Modell-Viewer funktioniert jetzt auch in der ausgelieferten Version; das nötige Hilfsprogramm wird mit dem Installer mitgeliefert (nur Windows).
- **Paket-Import: Client-Dateien werden sicher geschrieben**: `item_list.txt` und `itemdesc.txt` werden atomar geschrieben; bei einem Abbruch bleibt keine halb geschriebene Datei zurück. Schlägt ein Import fehl, werden sie aus der Sicherung wiederhergestellt, und „zurückgenommen“ erscheint nur noch, wenn es wirklich geklappt hat.
- **Paket-Import: Neupacken**: Das Neupacken hängt nur noch an der Option „Neu packen“ und nicht mehr an „Dateien schreiben“. Nach „Rückgängig“ wird der Client ebenfalls neu gepackt.
- **Rückgängig machen von Importen**: Gelöschte Icons tauchen nach dem Neupacken nicht mehr wieder im Archiv auf (Item-Importer und Paket-Import).
- **Packer hängt nicht mehr**: Der Packer belegt nicht mehr 100 % CPU, wenn er auf einem Ausgabekanal früher fertig ist. Läufe über 30 Minuten werden mit klarer Meldung abgebrochen.
- **Sicherungen überschreiben sich nicht mehr**: Mehrere Änderungen in derselben Sekunde ergeben jetzt getrennte Sicherungen.
- **item_list.txt**: Vorhandene Zeilenenden bleiben beim Bearbeiten erhalten.
- **Modell-Import**: Texturpfade aus fremden Modelldateien werden geprüft; Pfade, die aus dem Client-Ordner herausführen, werden übersprungen.
- **Umlaute in Serverdateien**: Reine ASCII-Dateien werden beim Speichern nicht mehr unbemerkt als UTF-8 abgelegt, sondern als Windows-1252. Nicht darstellbare Zeichen führen zu einer Fehlermeldung statt zu stillem Ersetzen.
- **Serverwechsel, MySQL-Fehler**: Schlägt die MySQL-Verbindung nach dem Wechsel fehl, wird der Fehler angezeigt statt „Verbunden“.
- **Sicherere Server-Befehle**: Pfade und Namen bei Build, Einspielen, Serversteuerung, Quest-, Wetter- und Broadcast-Neuladen werden korrekt maskiert. Der Pfad der Build-Arbeitskopie wird vor dem Abgleich geprüft (nicht leer, nicht „/“, nicht der Live-Quellbaum).
- **Backups**: Löschen und Wiederherstellen funktioniert nur noch mit Dateien im jeweiligen Backup-Ordner.
- **Handbuch und Notizen**: Links mit unsicheren Schemas (z. B. `javascript:`) werden nicht mehr als Link angezeigt.
- **Ungespeichert-Markierung bei Tabs**: Im Drop-Generator und Modul-Importer löscht ein unveränderter Tab die Markierung eines anderen nicht mehr. Strg+S speichert nur im gerade sichtbaren Tab.
- **Globale Suche**: Treffer springen auch dann an die richtige Stelle, wenn der Bereich schon offen ist.
- **Item-Editor**: Beim schnellen Wechsel zwischen Items landet die Beschreibung nicht mehr beim falschen Item. Ladefehler und unbekannte Items werden gemeldet.
- **Shop-Editor**: Beim schnellen Wechsel zwischen Shops werden keine Gegenstände des vorherigen Shops mehr angezeigt oder verändert. Die Shop-Liste ist per Tastatur bedienbar.
- **Fehlermeldungen statt Stille**: Fehlgeschlagene Suchen (Item entfernen, Referenz-Item), die Drop-Prüfung, das Aufheben fälliger Sperren und das Speichern von Importer-Einstellungen zeigen Fehler jetzt an.

- **Sicherheitsupdates**: Verwendete Bibliotheken (SSH, Datenbank, ZIP-Verarbeitung, TLS, Updater) sind auf Versionen ohne bekannte Sicherheitslücken aktualisiert. Das Verhalten der App ändert sich dadurch nicht.

### Entwicklung

- Clippy-Warnungen in allen Crates beseitigt, Code einheitlich mit `cargo fmt` formatiert (`rustfmt.toml`, max_width 140); CI prüft Formatierung und Clippy (`-D warnings`). Der Formatierungs-Commit steht in `.git-blame-ignore-revs` (`git config blame.ignoreRevsFile .git-blame-ignore-revs`).
- Neues Backend-Modul `clientfs` (atomares Schreiben, Backups, Locale-Suche, Codepages) ersetzt Duplikate in packtools, itemdesc und m2pkg; 46 Commands als `#[tauri::command(async)]`.
- Frontend: gemeinsame `util/num.rs`, `store/icons.rs`, `components/modal.rs`; Import-Logik in `package_logic.rs`/`icon_logic.rs` ausgelagert und getestet.
- Content-Security-Policy gesetzt, `get_credential` durch `has_credential` ersetzt, Capability `process:allow-restart` statt `process:default`.
- sqlx ohne Standard-Features (nur mysql, chrono, tls-rustls), `reqwest` 0.13 mit rustls wie der Updater, `base64` 0.22.
- CI/Release: Actions auf Commit-SHAs gepinnt, `permissions` minimal, tauri-cli fest auf 2.11.5, `rust-toolchain.toml`, Dependabot, `cargo audit` und E2E-Kompilierung in CI; der Release prüft einen grünen CI-Lauf auf master und baut den GR2-Sidecar mit.
- Release-Tools: Versionsersetzung nur noch an der richtigen Stelle (Top-Level-`version`, `[package]`, passender `Cargo.lock`-Eintrag), Zeilenenden bleiben erhalten, Überschriften in Code-Blöcken werden ignoriert.
- Dirty-Store nach (Bereich, Quelle) getrennt, Hooks `use_section_dirty`/`use_pending_selection`, Hilfe `util/confirm.rs`, Shell-Quoting-Helfer `util/shell.rs`.
- Notizdateien nach `docs/archiv/`, Test-Fixture nach `src-tauri/tests/fixtures/`, README und `howtorelease.md` aktualisiert.
- Abhängigkeiten wegen Sicherheitshinweisen (`cargo audit`) aktualisiert: russh 0.65, rusqlite 0.43, sqlx 0.9 (nötig wegen `libsqlite3-sys`-Konflikt), zip 9, tauri-plugin-updater 2.14 (mit Tauri 2.12), rustls, tokio u. a. sqlx 0.9 verlangt `AssertSqlSafe` für dynamisch gebaute SQL-Texte. Nicht behebbare Hinweise (unmaintained/Linux-GTK) stehen mit Begründung in `src-tauri/.cargo/audit.toml` und `ui/.cargo/audit.toml`. `build.rs` bettet das Common-Controls-v6-Manifest für alle Binärdateien ein, damit `cargo test --lib` unter Windows startet.

## [1.0.3] - 2026-11-17

### Geändert

- **Paket-Import: Vorschau bei vielen Items deutlich schneller**: Die Icons werden nicht mehr alle auf einmal geladen, sondern nach und nach als kleine Vorschaubilder. Die Liste erscheint sofort. Bei über 12.000 Items dauerte die Vorschau vorher rund 4 Minuten.
- **Paket-Import: Client wird nach dem Einspielen neu gepackt**: Die betroffenen Ordner (z. B. `icon` und `item`) werden automatisch in die `.epk`-Archive gepackt, damit der Client die neuen Dateien sieht. Der Bericht zeigt, was gepackt wurde. Schlägt das Packen fehl, steht ein klarer Hinweis im Bericht. Die Dateien selbst bleiben unverändert erhalten.
- **Paket-Import: Namen in die itemdesc.txt des Clients**: Die Namen der Items werden in `locale/<Sprache>/itemdesc.txt` eingetragen (Spalte Name). Vorhandene Beschreibungen bleiben, ersetzte Zeilen lassen sich über „Rückgängig“ zurücknehmen. Die frühere `item_names.txt` gibt es im Client nicht und wird nicht mehr benutzt.
- **Paket-Import: schnelleres Einspielen**: Das Paket bleibt während des Einspielens geöffnet, und das Journal (Grundlage für „Rückgängig“) wird nicht mehr nach jeder einzelnen Datei neu geschrieben.

### Behoben

- **Paket-Import: Modelle von Items landen im richtigen Archiv**: Hat die Datenbank für ein Item-Modell keinen Archiv-Eintrag, wird das Archiv `item` angenommen (wie im Client `pack/item/ymir work/item/...`). Im Bericht steht dazu ein Hinweis.
- **Paket-Import: Pakete mit Pfaden in unterschiedlicher Schreibweise lassen sich öffnen**: Das DB-Tool hat dafür im Manifest eine andere Schreibweise angegeben als im ZIP. Das führte zu „fehlt im ZIP“ und brach den ganzen Import ab. Gilt für Pakete, die nach dem Update des DB-Tools neu erzeugt werden.

## [1.0.2] - 2026-11-16

### Hinzugefügt

- **Paket-Import: item_proto automatisch erneuern**: Nach dem Einspielen in MySQL erzeugt der Paket-Import jetzt von selbst die Client-item_proto (mysql2proto) und legt sie in den Client (mit Backup der alten Datei). Abschaltbar im Reiter „Paket-Import“ unter „Einspielen“. Fehlt der mysql2proto-Ordner, steht im Bericht eine deutliche Warnung statt Stille.

### Behoben

- **Paket-Import: kein stilles „Nichts getan“ mehr**: Wurde am Client nichts geändert (keine Dateien im Paket, vermutete Dateien nicht angehakt, item_list.txt fehlt im Paket oder Client, alles schon vorhanden), steht das jetzt ganz oben im Bericht mit dem Grund. Der Bericht zeigt außerdem den verwendeten Client-Ordner und die geprüften Textdateien.

## [1.0.1] - 2026-11-15

### Geändert

- **Paket-Import: item_names.txt ist optional**: Gibt es die Datei im Client nicht, wird sie ohne Fehler übersprungen. Der Bericht erklärt dann, dass die Namen über die item_proto kommen. Die Beschreibung der Zieldateien im Reiter sagt jetzt klar, was wichtig (item_list.txt) und was optional ist.

### Hinzugefügt

- **Paket-Import: nächster Schritt und Knopf für die item_proto**: Nach dem Einspielen weist der Bericht darauf hin, dass die Client-item_proto neu erzeugt werden muss. Wurde in MySQL geschrieben, startet der Knopf „Client-item_proto jetzt erzeugen und einspielen“ mysql2proto und legt die Datei in den Client (mit Backup, wie im Item-Editor).

## [1.0.0] - 2026-11-15

### Behoben

- **Paket-Import findet Textdateien im Client**: Die Suche nach `item_list.txt` und `item_names.txt` schaut jetzt nicht nur in `locale/<Sprache>/`, sondern auch direkt in `locale/` und im Client-Ordner. Fehlt eine der Dateien, bricht der Import nicht mehr ab, sondern überspringt sie und meldet das im Bericht deutlich.

### Hinzugefügt

- **Eigene Zielpfade im Paket-Import**: Im Reiter „Paket-Import (DB-Tool)“ lassen sich `item_list.txt` und `item_names.txt` per Dateiauswahl von Hand angeben (wird gespeichert). Die Vorprüfung zeigt, welche Dateien verwendet werden; auch „Rückgängig machen“ funktioniert für Dateien außerhalb des Client-Ordners.
- **Effekt-Dateien (.msm/.mse) gut sichtbar**: Vermutete Effekt-Dateien stehen in der Liste der vermuteten Dateien ganz oben, mit Zähler und Knopf „Alle Effekte anhaken“. Sie werden wie alle vermuteten Dateien nur mitkopiert, wenn man sie anhakt.

## [0.40.2] - 2026-11-15

### Hinzugefügt

- **Paket-Import für DB-Tool-Pakete**: Im Item-Importer gibt es einen neuen Reiter „Paket-Import (DB-Tool)“. Er liest Import-Pakete im Format m2pkg (ZIP aus dem DB-Tool) und nimmt alles aus dem Paket selbst: Items, Namen und Dateizuordnung. Dateien, die sich mehrere Items teilen (z. B. 8 Waffen mit demselben Modell), stehen nur einmal im Paket und werden jedem Item zugeordnet. So entstehen bei einem Paket mit 56 Waffen auch wirklich 56 Items mit den richtigen Namen. Der bisherige Datei-/Ordner-Import bleibt unverändert.
- **Prüfung vor dem Import**: Format-Version und alle Prüfsummen des Pakets werden geprüft; bei einem Fehler wird nichts geschrieben. Die Vorschau zeigt jedes Item mit Icon, Name und den Warnungen aus dem Paket.
- **Vermutete Dateien und angenommene AntiFlags**: Dateien, die nur nach dem Namen zugeordnet sind, werden nicht ungefragt übernommen und lassen sich einzeln anhaken. Angenommene AntiFlags (Standard-Layout von Metin2, nicht aus den Daten belegt) müssen vor dem Einspielen ausdrücklich bestätigt werden.
- **Einspielen mit Backup und Rückgängig**: Client-Dateien kommen in den eingestellten Client-Ordner, `item_list.txt` und `item_names.txt` werden um die Zeilen ergänzt (vorhandene Vnum werden nicht doppelt eingetragen). Für den Server wählbar: SQL direkt in MySQL schreiben, nur SQL-Dateien bereitstellen oder beides. Bei bereits vorhandenen Vnum kann man überschreiben, behalten oder pro Import fragen. Vorher werden die betroffenen Dateien, Textzeilen und `item_proto`-Zeilen gesichert; nach dem Import gibt es einen Bericht und einen Knopf „Rückgängig machen“, auch später aus der Liste „Eingespielte Pakete“.

## [0.40.1] - 2026-11-13

### Hinzugefügt

- **„Wo wird das benutzt?“ zeigt Aufwertungen**: Der Bericht nennt jetzt auch Aufwertungs-Rezepte, die das Item als Material brauchen (mit den Items, die das Rezept nutzen), und aus welchem Item es durch Aufwerten entsteht.

### Behoben

- **„Wo wird das benutzt?“ fand jede Zahl in den Quests**: Für z.B. Schwert+0 (VNUM 10) kam jede Quest, in der irgendwo „10“ steht (100, 2010, `pc.level >= 10`, Texte). Jetzt zählen nur echte Item-Stellen: Item-Funktionen wie `pc.give_item2(10, …)`, `pc.count_item(10)`, `pc.remove_item(10)`, Vergleiche mit `item.vnum` und Trigger wie `when 10.use`. Texte und Kommentare werden ignoriert. Jeder Treffer zeigt Datei, Zeile und die Codezeile. Stellen, an denen die Zahl nur allein steht (z.B. in einer Tabelle), sind aufklappbar als „nicht als Item erkennbar“ aufgeführt.

## [0.40.0] - 2026-11-13

### Entwicklung

- **Release per Knopf**: Releases startet man jetzt in GitHub unter Actions › Release › „Run workflow“. Der Lauf zählt die Version hoch, macht aus „Unveröffentlicht“ den Abschnitt der neuen Version, setzt den Tag selbst und baut danach. Ein Tag, der ohne fertigen Release übrig geblieben ist, wird dabei auf den richtigen Stand verschoben.
- **Update-Datei wird zuverlässig geschrieben**: `updater/latest.json` landet auch dann auf master, wenn während des Baus ein Pull Request gemergt wurde. Bei 0.30.0 ging das schief, und installierte Apps fanden das Update nicht.

## [0.30.1] - 2026-11-13

### Geändert

- **„Modul-Importer“ heißt jetzt „Item-Importer“**: in der Seitenleiste, der Befehlspalette, im Seitenkopf, im Änderungsprotokoll und im Handbuch.
- **Suche nach einer Zahl findet mehr**: In der globalen Suche (Strg+Umschalt+F) und den Item-Suchen im Item-Importer liefert eine Zahl jetzt alle Items/Mobs, deren VNUM diese Ziffern enthält, der exakte Treffer steht oben. Vorher kam höchstens ein einziges Item.

### Behoben

- **Item-Suche zeigte nur 1 Item**: Je nach Datenbank-Schema (VNUM-Spalte mit oder ohne Vorzeichen) kamen alle Treffer mit VNUM 0 an und fielen in der Liste zu einem einzigen Eintrag zusammen. Betroffen waren vor allem die Item-Übersicht, außerdem Item-Editor-Suche, Referenz-Item-Auswahl und Cache-Abgleich. Die VNUM wird jetzt in beiden Varianten richtig gelesen.

## [0.30.0] - 2026-11-13

### Hinzugefügt

- **Drop-Check**: Im Drop-Generator prüft „Jetzt prüfen“ alle 5 Drop-Dateien auf einmal. Gemeldet werden Items, die es in item_proto nicht gibt (dann startet der Server nicht), Nummern, die der Server als Namen eines anderen Items liest (z.B. 1, 2, 14, 18, 24), unbekannte interne Namen in etc_drop_item.txt, Mobs, die es nicht gibt, und unlesbare Dateien. Das Ergebnis steht auch in der System-Diagnose auf dem Dashboard.
- **Speichern gesperrt bei unbekannten Items**: Mob-Drops, Common-Drops, Etc-Drops, Kisten-Gruppen und Zufalls-Gruppen werden nicht mehr gespeichert, wenn sie auf ein Item verweisen, das der Server nicht findet (nur mit Datenbankverbindung prüfbar).
- **Änderungsvorschau vor dem Hochladen**: Der Speichern-Dialog aller 5 Drop-Editoren zeigt, welche Zeilen sich gegenüber der Datei auf dem Server ändern (+/−, mit etwas Kontext).
- **„Was droppt dieser Mob?“**: Zeigt für einen Mob alle Drops aus Mob-Drops, Zufalls-Gruppen und den Common-Drops seines Rangs in einer Liste, mit realer Chance. Zu finden im Mob-Proto-Editor und im Mob-Drop-Editor („Alle Drops“).
- **Rang im Mob-Proto-Editor**: Über dem Zeilen-Editor stehen Name, Level und Rang des Mobs (PAWN bis KING) und ob er Common-Drops bekommt.
- **„Server jetzt neu starten“** direkt nach dem Speichern von Common-Drops, Etc-Drops, Kisten-Gruppen und Zufalls-Gruppen, die erst nach einem Neustart wirken. Nutzt die Befehle und die Wartezeit aus der Server-Steuerung.

### Entfernt

- **Account-Verwaltung › „Item geben / entfernen“**: Der Bereich schrieb rohe Zeilen in `player.item`, ohne dass die Bedeutung der Spalten (Fenster, Position, Besitzer) je gegen den Server geprüft wurde. Bei Live-Spielerdaten zu riskant; kann mit geprüften Feldern zurückkommen.

## [0.20.1] - 2026-11-12

### Behoben

- **Kein Terminal-Fenster mehr beim Entpacken**: `EterPackConsoleLz4.exe` (und der GR2-Sidecar des Modell-Viewers) laufen unter Windows jetzt unsichtbar im Hintergrund, statt bei jedem Archiv ein eigenes Konsolenfenster zu öffnen.

### Geändert

- **Entpacken läuft im Hintergrund weiter**: Man kann das Dashboard oder die Einstellungen während des Entpackens verlassen und weiterarbeiten; beim Zurückkommen wird der Fortschritt wieder angezeigt, am Ende kommt eine Meldung.
- **Entpack-Hinweis ganz oben auf dem Dashboard**: Der Hinweis „Client-Dateien sind noch gepackt“ steht jetzt direkt unter der Überschrift und ist deutlicher hervorgehoben. Während des Entpackens steht dort, welches Archiv gerade dran ist.

## [0.20.0] - 2026-11-12

### Geändert

- **Drop-Generator › Common-Drops neu gebaut**: `common_drop_item.txt` wird jetzt im echten Rang-Format gelesen (eine Zeile = eine Regel mit 4 Blöcken PAWN, S_PAWN, KNIGHT, S_KNIGHT zu je 6 TAB-Feldern). Der alte Tab hatte die Datei fälschlich im Format von `mob_drop_item.txt` erwartet. Neu: Regel-Liste mit Item-Icons, Rang-Chips, Suche und Rang-Filter; pro Rang eine Karte mit Level von/bis, Chance in echten Prozent (in die Datei kommt der Wert x 4) und „≈ jeder X. Mob“; optional ein eigenes Item pro Rang; Vorschau der fertigen Zeile mit sichtbaren TABs. Kommentarzeilen bleiben erhalten, Windows-Zeilenenden auch.
- **Prüfung vor dem Speichern**: fehlende oder doppelte TABs (mit Zeilennummer, direkt korrigierbar), Komma statt Punkt, VNUM nicht in item_proto, gesperrte VNUMs 1/2/14/18/24 und VNUMs, die der Server als Namen eines anderen Items liest, Chance über 400, falsche Level-Bereiche. Fehler sperren das Speichern, Hinweise (Regel komplett aus, unterschiedliche Level je Rang) nicht.
- **„Wo wird das benutzt?“** zeigt Common-Drops jetzt mit Rang und Level-Bereich.

## [0.19.0] - 2026-11-11

### Hinzugefügt

- **Client vorbereiten**: Ein frisch installierter Client enthält Icons, Modelle und Texte nur gepackt (`pack/*.epk`), deshalb blieben Item-Icons bisher leer. M2Manager findet jetzt `EterPackConsoleLz4.exe` im `pack`-Ordner selbst, zeigt die noch gepackten Archive an und entpackt sie per Klick. Vorhandene Dateien werden dabei nie überschrieben. Zu finden als letzter Schritt im Einrichtungs-Assistenten, unter Einstellungen › Client & Werkzeuge und als Hinweis auf dem Dashboard; die System-Diagnose meldet noch gepackte Icons/Texte.

### Geändert

- **Item-Icons laden deutlich schneller**: Statt für jedes nicht direkt gefundene Icon den ganzen Client-Ordner zu durchsuchen, baut M2Manager einmal einen Index auf und merkt sich bereits geladene Icons. Dateinamen werden wie unter Windows ohne Groß-/Kleinschreibung verglichen.

## [0.18.1] - 2026-11-10

### Hinzugefügt

- **Quest-Editor**: Code-Falten (Pfeile neben den Zeilennummern, Strg+Umschalt+[ / ] für den Block am Cursor, Strg+Alt+[ / ] für alle), Suchen und Ersetzen mit Strg+F (Groß-/Kleinschreibung, ganze Wörter, reguläre Ausdrücke, F3 / Enter springt zum nächsten Treffer) und Autovervollständigung beim Tippen bzw. mit Strg+Leertaste (Lua, Quest-Schlüsselwörter, alle Quest-Funktionen des Servers, Wörter aus der Datei). Rückgängig/Wiederholen (Strg+Z / Strg+Y) fasst Tippen wieder zu Schritten zusammen.

### Geändert

- **3D-Modell-Viewer**: Darstellung an three.js angeglichen (zweiseitige transparente Flächen in zwei Durchgängen, undurchsichtige Zeichenfläche, gleiche Texturumrechnung). Im Pixelvergleich mit three.js 0.185 weichen nach Laden, Drehen, Verschieben und Zoomen weniger als 0,05 % der Pixel ab.

## [0.18.0] - 2026-11-08

### Geändert

- **Komplette Oberfläche in Rust**: das Frontend ist von React/TypeScript auf Leptos (Rust, als WebAssembly im Tauri-Fenster) umgestellt. Funktionen und Texte bleiben gleich; Node.js/npm werden weder zum Bauen noch in CI/Release gebraucht.
- **Quest-Editor**: eigener Code-Editor mit Lua-Hervorhebung und Zeilennummern statt CodeMirror (ohne Code-Falten, Autovervollständigung und Strg+F).
- **3D-Modell-Viewer**: eigener WebGL-Renderer statt three.js (gleiche Bedienung, Darstellung nicht pixelgleich).

### Behoben

- **DB-Backups**: die Liste zeigt jetzt den eingestellten Backup-Ordner statt immer den Standardordner.

## [0.17.1] - 2026-10-28

### Behoben

- **In-App-Update**: v0.17.0 wurde versehentlich mit der Versionsnummer 0.16.0 gebaut, deshalb fanden installierte Versionen kein Update. 0.17.1 enthält dieselben Änderungen mit richtiger Versionsnummer; die Release-Pipeline bricht jetzt ab, wenn Tag und Version nicht zusammenpassen.
- **Kein eingebetteter GitHub-Token mehr**: die App fragt Updates ohne Token ab (Repo ist öffentlich). Ein abgelaufener Token kann die Update-Prüfung damit nicht mehr kaputt machen.

### Geändert

- **Server-Auswahl auf der Startseite**: das aktive Server-Profil lässt sich direkt oben auf der Startseite wechseln, dort gibt es auch „Neues Profil“ (erst Name, dann SSH, dann MySQL). Die Startseite lädt nach einem Wechsel automatisch neu. Eine bestehende Verbindung ohne Profil wird einmalig als erstes Profil übernommen.
- **Einstellungen neu gegliedert**: Seitennavigation mit Allgemein · Verbindung · Server-Pfade · Client & Werkzeuge · Benachrichtigungen · Updates; Server-Pfade in Karten nach Zweck gruppiert; jede Speicherung wird bestätigt, Fehler werden angezeigt statt still verschluckt.
- **Einstellungen übersichtlicher und responsiv**: nutzen die volle Fensterbreite, aktiver Bereich deutlich hervorgehoben mit eigener Kopfzeile, Karten mit Symbol, Beschriftung links und Eingabe rechts; auf schmalen Fenstern rutscht die Bereichsauswahl nach oben.
- **Größe der Oberfläche** (Allgemein): 90-150 %, auch per Strg + / Strg - / Strg 0.
- **Server-Pfade pro Profil**: Datei-Pfade auf dem Server, Arbeitsordner/Befehle der Server-Steuerung und Backup-Einstellungen gehören jetzt zum jeweiligen Server-Profil und wechseln beim Profilwechsel mit. Ältere Profile behalten beim Aktivieren die aktuellen Werte, bis sie einmal gespeichert werden.
- **Einheitlicher Seitenkopf auf allen Seiten** (Symbol, Titel, Hilfe-Knopf) und volle Fensterbreite statt fester Maximalbreite.
- **Ersteinrichtung** fragt zuerst den Profilnamen und legt daraus direkt das erste Server-Profil an.

### Entwicklung

- **CI**: Typecheck, Frontend-Build und alle Tests laufen bei jedem Pull Request automatisch.
- **Tests ohne fest eingetragene PC-Pfade**: Integrationstests nutzen die eingerichtete Verbindung bzw. `M2_TEST_CLIENT_DIR`/`M2_TEST_SETTINGS_DB`; drei Tests laufen jetzt mit erzeugten Testdaten überall.
- **README** neu geschrieben (vorher Tauri-Vorlage).

## [0.16.0] - 2026-10-26

Aufräum-Release: keine neuen Funktionen, dafür weniger Baustellen, eine übersichtlichere Sidebar und mehrere Fehlerbehebungen.

### Entfernt

- **System-Installer** komplett entfernt (war seit 2026-08-11 deaktiviert, wurde aber noch mitgebaut) - inklusive Handbuch-Seite, Backend-Befehlen und der Einstellung „Client-Quellcode-Ordner“. Der Code bleibt in der Git-Historie (v0.15.10).

### Geändert

- **Sidebar von 32 auf 26 Einträge** verkleinert, ohne Funktionen zu entfernen:
  - Item-Proto-Explorer und Item-Viewer sind jetzt eine **Item-Übersicht** mit Umschalter Liste/Kacheln.
  - Mob Drop Editor und Kisten-Editor sind nur noch als Tabs im **Drop-Generator** erreichbar.
  - **Tag/Nacht & Schnee** ist ein Tab in Server-Events.
  - **GM-Verwaltung** ist ein Tab in der Account-Verwaltung.
  - Backup-Browser und Datenbank-Backups sind jetzt ein Bereich **Backups** mit zwei Tabs.
- **Handbuch**: neue Seiten für Gilden-Verwaltung und Wirtschafts-Dashboard, verschobene Module mit Hinweis, wo sie jetzt zu finden sind.

### Behoben

- **Einstellungen gingen still verloren**: in Server-Steuerung, Bauen & Einspielen und beim Datenbank-Backup-Zeitplan wurde ein fehlgeschlagenes Speichern verschluckt - nach einem Neustart war ohne Hinweis der alte Wert zurück. Jetzt erscheint eine Fehlermeldung.
- **Strg+S im Drop-Generator**: im Tab Mob-Drops und im Tab Item-Gruppen hat Strg+S nie gespeichert.
- **Tests**: Rust-Tests, die nur auf dem Entwickler-PC laufen können (feste Pfade, Dev-Datenbank, Windows-Schlüsselbund), sind als ignoriert markiert - `cargo test` ist damit auf jedem Rechner grün.

## [0.14.0] - 2026-08-08

### Hinzugefügt

- **Handbuch** (`src/features/manual`, neues Tauri-Fenster "manual") — Nutzerwunsch: ein eingebautes Nachschlagewerk für M2Manager selbst, mit einem Hinweis-Knopf direkt in jedem Modul, der zum passenden Abschnitt springt. Architektur 1:1 vom bestehenden Quest-Wiki übernommen (eigenes Vite-Entry `manual.html`, eigenes `WebviewWindow`, `react-markdown`+`remark-gfm`, eigene Capability) - Unterschied: der Inhalt ist selbst verfasst, nicht aus einem externen Repo kopiert. 24 Seiten (1 Einführung + 23 Module), gruppiert wie die App-Sidebar. Neuer zentraler Helfer `src/lib/manual.ts::openManual(section)` - öffnet das Fenster neu oder fokussiert ein bereits offenes und springt per Tauri-Event zur richtigen Seite (Deep-Link beim Erstöffnen über den URL-Hash `manual.html#<section>`). Kleiner `HelpCircle`-Knopf neben dem Titel in allen 23 Modul-Seiten.

## [0.13.3] - 2026-08-08

### Hinzugefügt

- **System-Installer: `Placement::Replace`-Marker** — echter Nutzer-Bugreport: eine Zieldatei zeigte "existiert bereits, wird nicht überschrieben", obwohl neuer Code eingefügt werden sollte. Root Cause: die Datei nutzt `//REPLACE with:` (ersetzt den gefundenen Suchtext komplett statt daneben einzufügen) - ein dritter, real verbreiteter Marker-Typ (6× im ResizeWindow1.2-Paket allein, u.a. viermal in einer einzigen Datei), den der Parser bisher gar nicht kannte. Da `classify_marker_line` dafür `None` zurückgab, blieb der Parser im `CapturingAnchor`-Zustand hängen und absorbierte den kompletten Rest der Datei stillschweigend als nie abgeschlossenen Anker (0 Ops statt der echten automatisierbaren Blöcke) - betraf mehrere Dateien im Paket, nicht nur die gemeldete. Neuer `Placement::Replace` + `InsertionResolution::ReadyReplace` + `replace_lines()` (Gegenstück zu `splice_lines`) implementiert, Frontend-Vorschau/Diff entsprechend erweitert.

### Behoben

- **System-Installer: Tippfehler/Wortstellungs-Varianten führten zu stiller FALSCHER Automatik, nicht nur zu übersprungenen Blöcken** — beim Beheben des obigen Bugs zwei weitere reale Fälle gefunden (`PythonPlayerModule.cpp` im InGame-Admin-Paket): (1) `// serach` (Tippfehler statt `search`) wurde gar nicht erkannt, wodurch der nachfolgende `// add above`-Marker fälschlich als "add OHNE Suchtext" interpretiert wurde - ein leerer Anker löst sich automatisch auf "am Dateiende einfügen" auf, das wäre eine **stille, aber falsche** automatische Anwendung an der falschen Stelle gewesen, nicht nur ein übersprungener Block. `serach` jetzt als Alias für `search` erkannt. (2) `// little bit down add` (Marker-Wort "add" am Satzende statt am Anfang) wurde ebenfalls ignoriert - jetzt wird das letzte Wort einer unbekannten Kommentarzeile zusätzlich geprüft und als `FreeformInstruction` (manuelle Prüfung nötig) markiert statt komplett unsichtbar zu bleiben.

## [0.13.2] - 2026-08-08

### Geändert

- **Sidebar-Kategorien neu strukturiert** — Nutzerwunsch: fast alles lag im einen Sammeltopf "Datenbank-Editoren" (12 von 22 Bereichen), der Rest war 1-3 Einträge groß. Aufgeteilt in vier thematisch enger gefasste Gruppen: **Items & Ausrüstung** (Item Editor, Modul-Importer, Aufwertungs-Editor, Kisten-Editor), **Shops & Monster** (Shop-Editor, Mob-Proto-Editor, Mob Drop Editor), **Quests & Welt** (Quest Builder, Regen-Datei-Editor, Locale-Verwaltung), **Server & Accounts** (Server-Events, Account-Verwaltung, Datenbank-Explorer). Übersicht/Backups/Client-Assets/Systeme unverändert. Rein datengetrieben über `NAV_ITEMS`/`CATEGORY_ORDER` in `navigation.ts` - Sidebar und Command Palette (Strg+K) brauchten keine eigene Änderung.

### Behoben

- **System-Installer: lokale Zieldateien mit Windows-1252-Inhalt konnten nicht gelesen werden** — echter Nutzer-Bugreport: "stream did not contain valid UTF-8" beim Lesen einer lokalen Zieldatei (z.B. C++-Quellcode mit deutschem Kommentar). `read_target_content` nutzte für lokale Dateien `std::fs::read_to_string`, das strikt UTF-8 verlangt und sonst hart abbricht - derselbe Fehlerklasse, die schon Quest Builder/Mob Drop Editor betraf, dort aber bereits mit einem UTF-8-zuerst-dann-Windows-1252-Fallback gelöst war (bisher nur auf der SSH-Seite, nicht lokal). Denselben Fallback (`ssh::decode_bytes`, jetzt `pub(crate)`) auf den lokalen Lesepfad angewendet.
- **System-Installer: Systempaket-Dateien mit Windows-1252-Inhalt verschwanden lautlos aus der Sichtung** — verwandter Fund beim Beheben des obigen Bugs: `scan_system_package` übersprang jede nicht-UTF-8-Datei stillschweigend (`let Ok(..) = read_to_string(..) else { continue }`), ursprünglich gedacht um Bilder/Archivreste zu ignorieren, hat dabei aber auch echte cp1252-Textdateien (z.B. deutsche Kommentare/Locale-Strings im Paket) ohne jeden Hinweis verschluckt. Jetzt: Binärdateien werden über NUL-Bytes erkannt (dieselbe Heuristik wie z.B. bei `git`), alles andere wird mit demselben UTF-8/cp1252-Fallback gelesen statt geraten übersprungen zu werden.

## [0.13.1] - 2026-08-08

### Behoben

- **System-Installer: Fehler bei der Zielsuche wurden stillschweigend verschluckt** — echter Nutzer-Bugreport nach dem ersten Live-Test: C++-Dateien wurden nie gefunden ("er sucht wohl, aber findet nichts"), auch nach manuell gesetztem Pfad. Ursache gefunden: `searchTarget`/`setTargetPath` im Frontend fingen jeden Backend-Fehler ab und zeigten immer dieselbe generische "Zieldatei nicht gefunden"-Meldung, egal ob wirklich nichts gefunden wurde oder z.B. `binary_src_path` gar nicht konfiguriert war (live in der Einstellungs-DB des Nutzers verifiziert: tatsächlich leer) oder ein Zielpfad versehentlich auf einen Ordner statt eine Datei zeigte. Beide Stellen zeigen den echten Fehler jetzt an, Ordner-statt-Datei-Zielpfade werden serverseitig explizit erkannt statt einen kryptischen OS-Fehler durchzureichen.
- **System-Installer: Client-Zielsuche brauchte mehrere Minuten** — zweiter Teil desselben Bugreports. Ursache: jede einzelne Paket-Datei löste einen kompletten rekursiven Verzeichnis-Durchlauf über `client_path` aus (real oft der komplette Spielclient, beim Nutzer 58.166 Dateien), ein Systempaket mit einem Dutzend Client-Dateien hat diesen Baum also ein Dutzend Mal komplett durchsucht. Neue `find_local_files_by_names`/`find_remote_files_by_names` lösen alle Dateinamen einer Kategorie in einem einzigen Durchlauf bzw. SSH-Aufruf auf (neuer Befehl `find_system_targets_batch`, beim initialen Scan genutzt). Live gegen den echten 58k-Datei-Ordner gemessen: 11 Dateien einzeln 31,4s, gebündelt 2,9s.

## [0.13.0] - 2026-08-07

### Hinzugefügt

- **System-Installer** (neue Sidebar-Kategorie "Systeme") — baut fertige
  Community-"Systeme" (Server-/Client-Erweiterungen wie ResizeWindow oder
  InGame-Admin-Panels) automatisiert ein, statt jede Datei von Hand zu
  vergleichen. Erkennt die verbreitete `// search` / `// add above|below|
  inside|at the end`-Konvention (mehrere Schreibvarianten, mehrere Blöcke
  pro Datei, `##inside:`-Scope-Anker, ADDONS-Unterordner inkl.
  Bindestrich-verflachter Pfade) über einen abgestuften Anker-Suchalgorithmus
  (exakt → einrückungs-tolerant → kommentar-bereinigt → Teiltreffer), damit
  Kommentare mitten im Suchtext keinen Treffer verhindern. Zielpfad wird pro
  Datei über eine Dateiname-Suche vorgeschlagen (Server live per SSH, Client-
  Quellcode über neue Einstellung `binary_src_path`, Client-Installations-
  dateien über den bestehenden `client_path`) und kann jederzeit manuell
  überschrieben werden; nicht automatisch lösbare Fälle (Freitext-Anweisungen,
  mehrdeutige/fehlende Treffer) bleiben klar markiert zur manuellen Klärung
  stehen statt geraten zu werden. Jeder Einbau läuft mit Backup vor jedem
  Schreiben und einem Verlaufs-Eintrag mit Ein-Klick-Rückgängig-machen (exakt
  wie bei jedem anderen Editor in diesem Projekt).

## [0.12.0] - 2026-08-07

### Hinzugefügt

- **Quest Builder: Mehrschritt-Baukasten wiederholbar mit Cooldown** — neues
  Häkchen "Wiederholbar" + Cooldown-Tage-Feld. Schritt 1 wird per
  `get_time()` (echte, quellcode-verifizierte Quest-Funktion) gesperrt, bis
  der Cooldown abgelaufen ist, der letzte Schritt springt statt zu einem
  Abschluss zurück auf Schritt 1 und setzt dabei alle Töten-Zähler der
  Kette zurück.
- **Quest Builder: feste Bonus-Attribute als Belohnung** — jeder Schritt
  kann jetzt statt eines normalen Items ein Item mit fest eingebauten
  Attributen (z.B. "Max. HP +250") vergeben, derselbe Mechanismus wie bei
  der Vorlage "Item mit festen Boni verschenken".
- **Freitext-Assistent: manuelle Suche bei fehlgeschlagener Erkennung** —
  jeder nicht gefundene NPC/Item bekommt einen direkten "Suchen"-Knopf, der
  denselben Picker wie überall im Baukasten öffnet, mit der erkannten
  Namensphrase vorausgefüllt und sofort durchsucht.

### Geändert

- **Freitext-Assistent: robustere Satz-Erkennung** — mehr Belohnungs-
  Konjugationen erkannt ("erhalte", "bekommst", "kriegt" usw. statt nur der
  Grundform), und "wiederholbar alle N Tage" wird jetzt als eigene Klausel
  erkannt und in die neuen Wiederholbar-Felder übernommen statt als
  Textwust an die letzte Aktion angehängt zu werden. Ausgelöst durch einen
  echten Nutzertest, der zeigte, dass der ganze Rest eines Satzes an eine
  Namenssuche angehängt wurde, sobald kein bekanntes Muster mehr folgte.

## [0.11.0] - 2026-08-07

### Hinzugefügt

- **Quest Builder: Freitext-Assistent ("semi-KI")** — im "Neue Quest"-Dialog
  kann jetzt eine Freitext-Beschreibung ("Rede mit Hans, sammle 10
  Wolfsfelle, dann bekommt man 100 Yang.") automatisch in den Mehrschritt-
  Baukasten übersetzt werden, per Klick auf "Analysieren". Ausdrücklich
  **keine echte KI-Anbindung** — reine Mustererkennung (Schlüsselwörter/
  Regex-Klauseln + Fuzzy-Abgleich der genannten Namen gegen die echte
  Item-/Mob-/NPC-Datenbank über die bereits vorhandenen `search_items`/
  `search_mobs`-Befehle). Unsichere/nicht erkannte Teile werden als
  Hinweise angezeigt statt stillschweigend geraten zu werden — das Ergebnis
  landet immer im normalen, bereits bekannten Baukasten zur Prüfung, "Anlegen"
  bleibt der einzige Weg, wirklich eine Quest zu erstellen. Kein neuer
  Backend-Code nötig.

## [0.10.1] - 2026-08-07

### Geändert

- **Quest Builder: Mehrschritt-Vorlage nutzt jetzt echte `state`/`set_state`-Blöcke**
  statt des Fortschritts-Zähler-Workarounds aus 0.10.0. Der Nutzer wies darauf hin,
  dass das kopierte Community-Wiki aus denselben Server-Dateien stammt, die er
  einsetzt - daraufhin im echten Server-Quellcode geprüft statt einfach
  übernommen: `set_state`/`setstate` sind in `questlua_quest.cpp` real registriert
  und rufen über `CQuestManager::GetQuestStateIndex`/`PC::SetQuestState`
  (`questpc.cpp`) exakt den vom Wiki beschriebenen Mechanismus auf; `__COMPLETE__`
  ist dabei nur eine Namenskonvention, keine Engine-Sonderbehandlung. Jeder
  Schritt ist jetzt ein eigener `state <name> begin...end`-Block mit
  `set_state(...)`-Übergang statt eines `pc.getqf("step_index")`-Zählers mit
  `with`-Bedingung auf jedem `when`-Block - erzeugt idiomatischeren, leichter von
  Hand weiterbearbeitbaren Quest-Code. Zusätzlich verifiziert: `pc.getqf`/
  `pc.setqf` sind quest-global, nicht pro Zustand gescoped - die pro-Schritt-
  namensraum-isolierten Kill-Zähler (`kill_count_stepN`) bleiben deshalb weiterhin
  nötig.

## [0.10.0] - 2026-08-07

### Hinzugefügt

- **Quest Builder: Mehrschritt-Vorlage** — neue Vorlagenart "Mehrschritt-Quest",
  die beliebig viele der bekannten Bausteine (Dialog, Sammeln, Töten, Item
  benutzen) zu einer echten mehrstufigen Quest verkettet, ganz ohne Code
  (z.B. "Rede mit NPC" → "sammle 10 Wolfsfelle" → "töte den Boss" → "rede
  nochmal für die Belohnung"). Bewusst **keine** mehreren `state`-Blöcke/
  `set_state()` verwendet - diese Syntax ist nur aus dem 1:1 kopierten
  Community-Wiki bekannt und auf diesem Server nicht verifiziert. Stattdessen
  bleibt alles in einem `state start`, ein unsichtbarer Fortschritts-Zähler
  (`pc.getqf("step_index")`) schaltet die Schritte frei - exakt dasselbe
  bereits bewährte Muster, das die Kill-Quest- und Dungeon-Vorlage schon
  einsetzen. Kill-Schritte bekommen einen pro Schritt eigenen, namensraum-
  isolierten Zähler (`kill_count_stepN`), damit zwei Kill-Schritte in
  derselben Quest sich nicht gegenseitig überschreiben.

## [0.9.0] - 2026-08-07

### Hinzugefügt

- **Quest-Wiki** — neues, eigenständiges Fenster im Quest Builder (Knopf
  "Wiki öffnen"), das die komplette Community-Dokumentation
  [metin2-quest-docs von wielandino](https://github.com/wielandino/metin2-quest-docs)
  1:1 mit Quellenangabe enthält (Einführung, Erste Schritte, Grundkonzepte,
  8-teilige API-Referenz, Benutzeroberfläche, Fortgeschrittene Themen, Best
  Practices, Kurzreferenz) — durchsuchbar (Titel + Volltext), mit
  Sidebar-Navigation identisch zur Gliederung des Original-Repos. Läuft als
  echtes zweites Tauri-Fenster (eigener Vite-Einstiegspunkt `wiki.html`,
  eigene Capability), damit es parallel zum Schreiben eines Quests offen
  bleiben kann, statt einen bestehenden Bereich zu ersetzen.

## [0.8.1] - 2026-08-07

### Behoben

- **Bauen & Einspielen: `libsql` brach mit `'mysql/mysql.h' file not found`
  ab** — jedes Makefile bindet Drittanbieter-Bibliotheken über einen
  relativen Pfad ein (`-I../../../extern/FreeBSD/...`), der voraussetzt,
  dass `extern/` neben `server/` liegt, genau wie im Live-Baum. Die
  Arbeitskopie hatte bisher nur `server/` synchronisiert, ohne dass ihr
  Elternordner ein `extern/` besäße. Fix: zusätzlich ein Symlink
  `extern -> <Live-extern>` neben der Arbeitskopie (kein Kopieren nötig,
  wird nie verändert). Live gegen den echten Server verifiziert: `game`
  und `db` bauen jetzt beide sauber in der Arbeitskopie durch.

## [0.8.0] - 2026-08-07

### Hinzugefügt

- **Server-Events** — neuer Bereich zum An-/Ausschalten und Einstellen der
  Server-Events (Doppel-Drop, Doppel-EXP, Doppel-Yang, Monster-/Spieler-
  Schaden, 17 saisonale Sonder-Drops wie Halloween/Valentinstag/Ostern),
  statt roher `eventflag`-GM-Befehle im Spiel. Alles gegen den echten
  Server-Quellcode verifiziert (`questmanager.cpp`, `item_manager.cpp`,
  `cmd_gm.cpp`): Raten-Multiplikatoren (100 = normal, ungesetzt = ebenfalls
  100) und saisonale Sonder-Drops (ungesetzt = Event komplett aus, "je
  kleiner der Wert desto häufiger"-Formel) haben grundverschiedene
  Standardwert-Bedeutung — im Tab entsprechend unterschiedlich erklärt.
  Änderungen wirken wie bei `refine_proto` erst nach einem
  Server-Neustart (nur einmal beim DB-Start geladen); zu jedem Wert gibt
  es deshalb zusätzlich einen kopierbaren `eventflag ...`-GM-Befehl für
  sofortige Wirkung ohne Neustart. Plus ein Bereich für beliebige weitere/
  eigene Flags, da das System vollständig offen ist (jeder Name geht).
- **`EVENT.md`** — dokumentiert, wie neue (noch nicht existierende)
  Server-Events erstellt werden können, wie schnell das jetzt dank des
  Bauen-&-Einspielen-Werkzeugs geht, und eine ehrliche Einschätzung, ob
  ein komplett generischer "Event-Ersteller" ohne jede Quellcode-Änderung
  realistisch wäre.

## [0.7.0] - 2026-08-07

### Hinzugefügt

- **Account-Verwaltung: Liste, Anlegen, Passwort zurücksetzen** — statt nur
  Suche gibt es jetzt eine durchblätterbare Liste aller Accounts (mit
  optionalem Login-Filter), einen "Neuer Account…"-Dialog (Login, Passwort,
  optional Reich) und pro Account einen "Passwort"-Knopf zum Zurücksetzen.
  Passwörter sind live gegen den echten Server verifiziert ein
  MySQL-`PASSWORD()`-Einweg-Hash (41-Zeichen `*...`-Hash, exakt wie der
  echte Login-Check in `input_auth.cpp`/`db.cpp` es erwartet) — ein
  bestehendes Passwort lässt sich technisch nicht auslesen, deshalb gibt es
  nur "Zurücksetzen", kein "Anzeigen". Anlegen/Zurücksetzen laufen über
  eigene Commands (nicht den generischen Zeilen-Editor), damit das Passwort
  garantiert über `PASSWORD()` gesetzt wird statt versehentlich als
  Klartext in die Spalte zu landen.

## [0.6.0] - 2026-08-07

### Hinzugefügt

- **Generische Aufwertungs-Boost-Schriftrollen** — Server-Quellcode-Patch
  (`char_item.cpp`, live auf dem Server eingespielt) erlaubt jetzt neue
  Schriftrollen, deren Erfolgschance/Fehlschlag-Verhalten direkt aus der
  `item_proto`-Zeile kommt (`value0` ≥ 7, `value2` = Erfolgschance,
  `value3` = Verhalten bei Fehlschlag), statt für jede neue Schriftrolle
  wieder harten C++-Code zu brauchen. Die 7 bestehenden Alt-Schriftrollen
  (Musin/Memo/Drachenblut/Yongsin/Yagong/Hyuniron/Chukbok) bleiben
  unverändert. Hinweistext dazu im Item Editor.
- **Server-Quellcode Bauen & Einspielen** — komplett neuer Bereich, der
  Metin2-Server-Quellcode auf dem Live-Server über SSH baut (immer in
  einer separaten Arbeitskopie, nie im Live-Quellbaum) und das Ergebnis
  bei Bedarf live einspielt: Quellcode-Kopie synchronisieren, gezielt
  Bibliotheken/Programmdateien (neu) bauen mit Live-Log, automatisches
  Backup der aktuellen Programmdatei(en) vor jedem Einspielen,
  Live-Prüfung nach dem Neustart (zwei `ps`-Momentaufnahmen, erkennt eine
  Absturzschleife), vollständiger Verlauf mit Ein-Klick-Rückgängig-machen.
  Erstes Feature im Tool mit **eingetippter** statt nur geklickter
  Bestätigung vor dem eigentlichen Einspielen — alle Channels und der
  Login-Server teilen sich per Symlink eine einzige Programmdatei, es
  gibt keinen Testserver, jede Version betrifft sofort den kompletten
  Live-Server gleichzeitig (live gegen den echten Server verifiziert,
  nicht angenommen).

## [0.5.5] - 2026-08-07

### Hinzugefügt

- **Kisten-Editor: Kisten-Item direkt einrichten** — bei der
  Kisten-Item-VNUM gibt es jetzt „Item suchen & einrichten…“: Item per
  Name/VNUM suchen und mit einem Klick automatisch auf Typ GIFTBOX (23) +
  „Stapelbar" umstellen, statt das manuell im Item Editor zu erledigen.
  Ist das gefundene Item noch kein GIFTBOX, fragt das Tool vorher explizit
  nach Bestätigung (Typänderung an einem bestehenden Item ist nicht
  rückstandslos rückgängig zu machen). Der bestehende VNUM-Hinweis bietet
  denselben Einrichten-Button jetzt auch direkt an, wenn schon eine VNUM
  eingetragen ist, die nur an Typ/Stapelbar-Flag hakt.

## [0.5.4] - 2026-08-07

### Hinzugefügt

- **Item Editor: Beschreibung/Kurzbeschreibung** — zwei neue Felder direkt
  im Item Editor lesen/schreiben `locale/<lang>/itemdesc.txt`, den
  clientseitigen Tooltip-Text eines Items (existiert nicht als
  `item_proto`-Spalte, daher bisher nirgends im Tool auffindbar). Reine
  lokale Datei-Operation im Client-Ordner (mit Backup wie bei den anderen
  Text-Datei-Editoren), keine Server-/SFTP-Beteiligung — ein
  Client-Neustart/-Relog reicht, kein Server-Neustart nötig.
- **Quest Builder: Vorlage "Item mit festen Boni verschenken"** — für
  vorgegebene Attribute auf einem Belohnungs-Item (z.B. "Schwert+9 mit INT
  500, STR 700"), was über die Kisten-Loot-Tabelle nicht möglich ist (die
  kennt nur VNUM+Anzahl+Chance). Nutzt `pc.give_item2_select` +
  `item.set_value` (bis zu 4 Attribut-Slots, Dropdown mit denselben
  Attribut-Typen wie bei `applytype0-3` im Item Editor) — beides bereits im
  Server-Quest-Lua vorhanden, keine Server-Quelltext-Änderung nötig.

## [0.5.3] - 2026-08-06

### Geändert

- Kisten-Editor: fehlender Hinweis nachgetragen, dass Änderungen an
  `special_item_group.txt` erst nach einem Server-Neustart wirken (der
  Game-Prozess liest die Datei nur beim Start ein, es gibt dafür keinen
  `/reload`-Unterbefehl - im echten Quellcode geprüft). Bis dahin meldet
  die Kiste beim Öffnen „Du hast nichts erhalten." und wird dabei nicht
  verbraucht, was sonst wie ein Bug aussieht. Zusätzlich wird die
  eingetragene Kisten-Item-VNUM jetzt sofort gegen den echten
  `item_proto`-Eintrag geprüft (Name/Typ-Anzeige, Warnung bei falschem
  Typ oder unbekannter VNUM) - vorher konnte eine falsche VNUM (Tippfehler,
  oder das Item hat gar nicht Typ GIFTBOX) genau denselben stillen
  Fehlschlag auslösen, ohne dass der Editor das anzeigte.

## [0.5.2] - 2026-08-06

### Geändert

- Kisten-Editor: das Betrags-Feld eines Beute-Eintrags hieß bei jedem
  Eintrag „Anzahl" — bei „Gold" (Yang) oder „EXP" liest sich das nicht
  wie ein Betrag, obwohl das Feld dort genau dafür gedacht ist. Heißt
  jetzt kontextabhängig „Betrag (Yang)" / „Betrag (EXP)" / „Wert".

## [0.5.1] - 2026-08-06

### Geändert

- Icon-Item-Importer: die Werte-Felder (`value0`–`value5`) zeigen jetzt,
  wenn bekannt (Waffe/Rüstung), ihre echte Bedeutung statt nur der
  rohen Spaltennamen, plus einen Hinweistext dazu. Außerdem steht jetzt
  explizit dabei, dass ein Wert sich nur pro Aufwertungs-Stufe ändert,
  wenn „wächst mit Stufe" angehakt ist — unangehakte Werte bleiben über
  die ganze Kette konstant.

## [0.5.0] - 2026-08-06

### Hinzugefügt

- **Modul-Importer: Icon-Item-Modus** — neuer zweiter Modus für Items ganz
  ohne 3D-Modell (Schuhe, Ketten, Schilder, Ohrringe, Armbänder,
  Verbrauchsgegenstände, …): Ordner mit Bilddateien wählen, pro Bild ein
  Item mit frei wählbarem Typ/Subtyp/Trageort und einzeln einstellbaren
  Basiswerten anlegen. Jedes Item kann optional seine eigene
  Aufwertungs-Kette bekommen (eigene Maximalstufe, eigenes Wachstum pro
  Wert einzeln markierbar).
- **Kisten-Editor** — neuer Bereich zum Bearbeiten der Beute-Tabelle einer
  mehrfach öffenbaren Kiste (`special_item_group.txt`). Die „verbleibende
  Anzahl“ beim Öffnen ist dabei keine Extra-Funktion, sondern einfach die
  Stapelanzahl des Kisten-Items selbst — dafür ist keine Server-Änderung
  nötig, nur der Item-Typ „GIFTBOX“.

## [0.4.0] - 2026-08-06

### Hinzugefügt

- **Modul-Importer: automatische Aufwertungs-Kette** — importierte Waffen
  und Rüstungen können jetzt optional direkt eine vollständige `+0` bis
  `+N`-Kette bekommen (einstellbare Maximalstufe, einstellbares
  prozentuales Werte-Wachstum pro Stufe), statt nur einer einzelnen,
  nicht aufwertbaren Stufe. Icon und 3D-Modell werden dabei nur einmal
  angelegt und über die ganze Kette geteilt (wie bei Stock-Items).
  Gold-Kosten/Erfolgschance pro Stufe folgen der echten Stock-Vorlage
  dieses Servers; Materialien lassen sich danach jederzeit im
  Aufwertungs-Editor ergänzen. Rückgängig-machen entfernt jetzt auch
  nicht mehr benötigte Aufwertungs-Rezepte mit.

## [0.3.0] - 2026-08-06

### Hinzugefügt

- **Aufwertungs-Editor (Refine)**: neuer Bereich, der die komplette
  Aufwertungs-Kette eines Items visualisiert (alle Stufen, benötigte
  Materialien, Gold-Kosten, Erfolgschance) statt roher
  `refine_proto`-Zeilen im Datenbank-Explorer. Rezepte lassen sich direkt
  anlegen, bearbeiten oder wiederverwenden (inkl. Warnung, wenn ein
  Rezept von mehreren Items gemeinsam genutzt wird), und zu jedem
  Material gibt es einen „Woher bekomme ich das?"-Hinweis (Mob-Drops und
  NPC-Shops). Wichtig: Änderungen an Aufwertungs-Rezepten wirken erst
  nach einem Server-Neustart, da der Server `refine_proto` nur beim
  Start aus der Datenbank lädt (kein Client-Repack wie bei anderen
  Editoren) — im Bereich entsprechend markiert.

## [0.2.4] - 2026-08-06

### Behoben

- Modul-Import brach mit `stream did not contain valid UTF-8` ab und nahm
  alle bereits angelegten Items zurück, sobald irgendein Dateiname im
  `item`-Ordner (auch aus einem früheren, unabhängigen Import) einen
  Umlaut enthielt — die Ausgabe der Pack-Tools wird jetzt korrekt als
  Windows-1252 statt strikt als UTF-8 gelesen.
- Rückgängig-machen nach einem fehlgeschlagenen Import entfernte bisher
  nur den Datenbank-Eintrag, nicht Icon und `item_list.txt`-Zeile — blieb
  als Datenmüll liegen. Der Rollback räumt jetzt vollständig auf.

## [0.2.3] - 2026-08-06

### Behoben

- Importierte Waffen mit einem Modell, dessen Textur-Referenz vom
  Grafiker als **absoluter** Pfad exportiert wurde (z. B.
  `D:\ymir work\...\skin.dds` statt eines relativen Pfads), zeigten im
  Client keine Textur (Waffe erscheint weiß) — betraf tatsächlich
  **beide** bereits importierten Waffen-Sets (FrostEdge, FireDragon), nur
  eines wurde gemeldet. Ursache im echten Client-Quellcode verifiziert:
  bei einer absoluten Referenz sucht der Client exakt diesen Pfad und
  nur in gepackten `.epk`-Dateien, nie in losen Dateien. Der
  Modul-Importer platziert die Textur jetzt zusätzlich am exakten
  virtuellen Pfad, den das Modell erwartet (per GR2-Parser zur
  Import-Zeit ermittelt). Beide bereits live importierten Waffen-Sets
  wurden nachträglich repariert.

## [0.2.2] - 2026-08-06

### Geändert

- Modul-Importer: importierte Waffen-Modelle heißen jetzt `<vnum>.gr2`
  statt beim Original-Dateinamen des Pakets (z. B. `2h.gr2`) zu bleiben —
  konsistent mit der bereits vnum-basierten Icon-Benennung. Zugehörige
  Texturen behalten weiterhin ihren Original-Dateinamen (wird sowohl vom
  Modell selbst als auch vom Textur-Lookup so erwartet).

### Geklärt

- Die per-Item `.msm`-Dateien unter `pack/item/ymir work/item/*.msm`
  (z. B. `00010.msm`) werden von diesem Client **nicht** gelesen — im
  echten Client-Quellcode verifiziert. Für Waffen reicht der bereits vom
  Modul-Importer geschriebene `item_list.txt`-Eintrag vollständig aus,
  eigene `.msm`-Dateien müssen dafür nicht angelegt werden.

## [0.2.1] - 2026-08-06

### Geändert

- Frontend-Build gibt keine „chunks larger than 500 kB"-Warnung mehr aus:
  alle Sidebar-Bereiche außer dem Dashboard laden jetzt erst bei Aufruf
  nach (`React.lazy`), statt alle 18 Panels in ein einziges 1,5-MB-Bundle
  zu packen. Haupt-Bundle jetzt 327 kB.
- Release-Builds (`npm run release`) sind spürbar schneller: das Rust-
  Release-Profil nutzt jetzt Thin- statt Fat-LTO (gemessen auf diesem
  Rechner: 7:55 Min → 4:01 Min bei einem inkrementellen Rebuild), bei
  praktisch gleicher Programmgröße/-geschwindigkeit.

## [0.2.0] - 2026-08-06

### Hinzugefügt

- **Modul-Importer**: automatischer Import fertiger Ausrüstungs-Pakete
  (Waffen und/oder Rüstung, auch gemischt in einem Ordner) über einen
  generischen Ordner-Scan, der unabhängig von der genauen Struktur des
  gelieferten Pakets funktioniert (nicht mehr auf ein einziges festes
  Layout beschränkt).
  - Waffen: automatische Subtyp-Erkennung über Dateinamens-Aliase,
    Icon-Zuordnung per Fuzzy-Matching, Textur-Kopie neben dem Modell,
    Klassen-Beschränkung je Waffentyp.
  - Rüstung: automatische 3D-Modell-Verknüpfung für weibliche Charaktere
    über die Client-eigene `.msm`-Datei (`ShapeData`-Eintrag); männliche
    Körpermodelle bleiben vorerst manuelle Arbeit (im Importer erklärt,
    warum).
  - Import-Verlauf mit vollständigem Rückgängig-machen pro importiertem
    Paket, sowie Einzel-Item-Entfernung unabhängig vom Verlauf.
  - Referenz-Item-Übernahme für Beispielwerte (Schaden/Verteidigung,
    Preise, Flags).

### Behoben

- Neu angelegte Item-Icons wurden im Client teilweise **unsichtbar**
  dargestellt (Inventar-Slot leer, nur der Tooltip beim Hovern zeigte noch
  etwas an) — Ursache war eine RLE-komprimierte TGA-Ausgabe, die der
  Client nicht zuverlässig lesen kann. Der TGA-Export schreibt jetzt
  unkomprimiert, im selben Format wie die Original-Client-Icons.
- Die Referenz-Item-Übernahme im Modul-Importer konnte still fehlschlagen,
  ohne dass die gewählten Werte tatsächlich ins neue Item übernommen
  wurden.
- Der Waffen-Modell-Import kopierte nur die `.gr2`-Datei, nicht die
  zugehörigen Textur-Dateien — die Waffe erschien im Client untexturiert.

## [0.1.0] - 2026-08-03

Erste funktionsfähige Version. Wesentliche Bereiche:

### Hinzugefügt

- Grundgerüst (Tauri v2 + React/TS/Vite), Dark/Light-Theme, i18n (DE/EN),
  Command Palette (Strg+K)
- Verbindungsverwaltung (SSH + MySQL) mit sicherer Zugangsdaten-Speicherung
  über den Windows Credential Manager
- Dashboard mit Server-Ressourcen-Monitoring, Server-Übersicht (IP/RAM/
  Speicherplatz) und Discord-Webhook-Benachrichtigungen bei Server-Absturz
- Server-Steuerung (Start/Stop/Neustart/Logs löschen/Quests neu laden)
- Generischer Database Explorer für beliebige Tabellen
- Shop Editor mit Live-3D-NPC-Vorschau, echten Item-Icons und dem
  40-Slot-Limit des Client-Fensters
- 3D-Modell-Viewer (GR2) über einen 32-Bit-Sidecar-Prozess, der die
  eigene `granny2.dll` des Clients lädt
- Item Editor (Anlegen/Bearbeiten/Duplizieren), alle Flag-/Typ-Tabellen
  gegen den echten Server-Quellcode verifiziert
- Mob Drop Editor, Mob-Proto-Editor, Quest Builder (inkl. 6 Vorlagen für
  gängige Quest-Muster), Regen-Datei-Editor mit Kartenansicht
- Locale-String-Verwaltung, Backup-Browser mit Diff-Ansicht,
  automatisierte Datenbank-Backups
- Account-/Spieler-Verwaltung, Icon-/Textur-Browser, TGA-Konverter
- Sidebar mit Kategorien, Favoriten/Zuletzt-verwendet und Hinweis auf
  ungespeicherte Änderungen

Vollständige Detail-Historie mit allen Einzelschritten: siehe `docs/archiv/STATUS.md`.
