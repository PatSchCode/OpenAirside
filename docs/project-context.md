# Project Context

<!-- Projektspezifischer Kontext von OpenAirside. Wird zu Sessionbeginn als erste Datei gelesen.
     Stand: Initialisierung (Modus 2) vom 2026-10-13.
     Klassifikation: Klasse G (Groß), siehe ADR-001. Stack und Versionen: ADR-002. -->

<!-- ANCHOR:kerndaten -->
## 1. Kerndaten

- **Projektname:** OpenAirside
- **Kurzbeschreibung:** Freie, umfassende Flughafenmanagementsimulation für Windows, Linux und macOS. Spieler planen, bauen und betreiben große Flughäfen mit Infrastruktur, Personen, Gepäck, Flugzeugen, Wirtschaft und Managementwerkzeugen. Technisch ist sie auf sehr große Flughäfen ausgelegt. Verbindliche Vision: `docs/vision.md` (ADR-047); die frühere Engführung in `docs/vision-2.md` ist historisch.
- **Status:** Konzeption
- **Version (SemVer):** v0.0.0 (vor der ersten Umsetzung)
- **Dokumentationssprache:** Deutsch
- **Codesprache (Kommentare, Variablennamen):** Englisch
- **Projekttyp:** Desktop-Spiel (Wirtschaftssimulation/Tycoon), Einzelspieler; Mixed (Rust-Kern, TypeScript-Präsentation)

<!-- ANCHOR:zielgruppe-und-nutzungskontext -->
## 2. Zielgruppe und Nutzungskontext

- **Primäre Nutzer:** Spieler von Aufbau- und Wirtschaftssimulationen, die große Flughäfen bauen und betreiben wollen, auch die Community anderer Flughafenspiele des Genres; Maßstab für das Spielerlebnis ist der Projektinhaber. Kein technisches Vorwissen nötig. Beteiligte und Anwendungsfälle: `docs/requirements.md`.
- **Sekundäre Nutzer / Betreiber:** keine Betreiber. Spieler installieren das Spiel lokal aus GitHub Releases. Später Modder, Übersetzer und Grafiker als Mitwirkende.
- **Erwartete Last:** Einzelspieler, lokal. Simulationslast: Referenzszenario mit mindestens 10.000 gleichzeitig simulierten Personen (Abschnitt 6, Performance).
- **Nutzungsumgebung:** Desktop unter Windows, Linux und macOS 13+ auf Apple-Chips (ADR-012). Hardware-Untergrenze: integrierte Grafik. Zielhardware: Mittelklasse-PC (Abschnitt 6).

<!-- ANCHOR:technischer-stack -->
## 3. Technischer Stack

Entschieden in **ADR-002** (2026-10-13) unter der Bedingung des Leistungsnachweises in Phase 1; der Nachweis ist erbracht (ADR-014), die Stack-Bestandteile sind in `architecture.md` `[BELASTBAR]` (Grenzen nach ADR-017). Versionen nach der folgenden Regel „ausgereifte Linie", von der KI gegen offizielle Quellen belegt und vom Menschen am 2026-10-13 zeilenweise bestätigt.

- **Mindestreife neuer Linien:** mindestens ein Fehlerkorrektur-Release (x.y.1) **und** erste Version der Linie mindestens 1 Monat alt. Ausnahme: Projekte, die nie Patch-Releases veröffentlichen (rayon), gelten ab 3 Monaten Alter als reif.
- **Geplante Projektdauer:** 2 Jahre (bis Ende 2028). Linien mit rollierendem Unterstützungsmodell (Electron, Rust) erreichen das nie; sie werden über wiederkehrende Update-Schritte im Fahrplan nachgezogen.

### Fixiert

#### Sprachen und Laufzeiten

- Rust 1.98.1, festgeschrieben in `rust-toolchain.toml` — Verifiziert: 2026-10-13, Quelle: github.com/rust-lang/rust RELEASES.md (1.99.0 ohne Patch)
- TypeScript 6.0.3 — Verifiziert: 2026-10-13, Quelle: npm; TypeScript 7 nicht kompatibel mit typescript-eslint (Peer `<6.1.0`, Issue typescript-eslint#12518)
- Node.js 26.11.1 für Werkzeuge (LTS ab 2026-10-28) — Verifiziert: 2026-10-13, Quelle: github.com/nodejs/Release schedule.json
- Electron 44.9.3 (bringt Node 24.22.0 und Chromium 152 mit; gemessen im Rauchtest am 2026-10-25) — Verifiziert: 2026-10-25, Quelle: npm (44.9.3 veröffentlicht 2026-10-21), Advisory GHSA-jr5w-w6x2-84p9 (betrifft bis 44.9.0), Lebensende laut releases.electronjs.org/schedule unverändert 2027-03-02; zuvor 44.7.0 (2026-10-13), Anhebung in Schritt Q.4

#### Frameworks und Bibliotheken (Präsentation)

- React 19.2.8 — Verifiziert: 2026-10-13, Quelle: npm (19.3 ohne Patch)
- Tailwind CSS 4.3.3 — Verifiziert: 2026-10-13, Quelle: npm
- TanStack Table 9.2.8 — Verifiziert: 2026-10-13, Quelle: npm (9.3 einen Tag alt)
- PixiJS 8.20.1 (WebGL2; WebGPU nur optional) — Verifiziert: 2026-10-13, Quelle: npm (8.21/8.22 ohne Patch)
- Vite 8.3.4 — Verifiziert: 2026-10-13, Quelle: vite.dev/releases
- electron-builder 26.16.1 (explizit pinnen, npm-Tag `latest` ist veraltet) — Verifiziert: 2026-10-13, Quelle: GitHub-Releases electron-userland/electron-builder

#### Rust-Kern und Anbindung

- Betriebsart des Kerns: natives Node-Modul (napi-rs) in einem Electron-Utility-Prozess (ADR-009, `[BELASTBAR]` seit ADR-014)
  - napi 3.12.7, napi-derive 3.6.12, @napi-rs/cli 3.9.1 (Node-API 10 in Electron 44) — Verifiziert: 2026-10-13, Quelle: crates.io, npm; napi-derive 3.6.12 zieht napi-derive-backend 6.1.5 und baut ohne Festsetzung (ADR-018, Messung im frischen Workspace)
  - napi-build 2.4.4 (Begleit-Crate, von napi 3.12.7 mit `^2.4.4` verlangt) — Verifiziert: 2026-10-13, Quelle: crates.io
  - zurückgestellt, nicht im Stack: wasm-bindgen 0.2.128 für WebAssembly mit Threads, Neubewertung in Fahrplan-Schritt Q.2
- serde 1.0.229, rayon 1.12.0, ts-rs 12.0.1 — Verifiziert: 2026-10-13, Quelle: crates.io
- serde_json 1.0.157 in der Brücken-Crate über napi `serde-json` (ADR-024; bringt itoa 1.0.18 und zmij 1.0.23 mit, beide MIT) und seit ADR-025 im Kern für den Datenpaket-Lader — Sicherheitsupdate ADR-058; verifiziert: 2026-12-11, Quelle: crates.io-Index und GitHub-Release
- serde_path_to_error 0.1.20 und semver 1.0.28 im Kern für den Datenpaket-Lader (ADR-025) — Verifiziert: 2026-10-18, Quelle: crates.io
- schemars 1.2.2 nur hinter dem Kern-Feature `schema` für die JSON-Schema-Dateien der Datenpakete (ADR-025; bringt schemars_derive, serde_derive_internals, dyn-clone, ref-cast mit, alle MIT bzw. MIT OR Apache-2.0) — Verifiziert: 2026-10-18, Quelle: crates.io (1.2.3 bei der Prüfung 6 Tage alt)
- postcard 1.1.3 (ohne Standard-Features, `use-std`; bringt cobs 0.3.0 mit) und miniz_oxide 0.9.1 (bringt adler2 2.0.1 mit) im Kern für den Spielstand (ADR-027; alle MIT bzw. MIT OR Apache-2.0, Zlib, 0BSD) — Verifiziert: 2026-10-19, Quelle: crates.io

#### Werkzeuge im Build (nicht ausgeliefert)

- resvg 0.48.1 ohne Standard-Features im Werkzeug-Crate `tools/assets` für die Rasterung der SVG-Grafiken zu Atlanten und Programmsymbol (ADR-033; bringt usvg 0.48.1, tiny-skia 0.12.0, png 0.18.1 und 31 weitere Crates mit, alle MIT, Apache-2.0, BSD-2/3-Clause, Zlib oder 0BSD) — Verifiziert: 2026-10-19, Quelle: crates.io

#### Persistenz und Paketverwaltung

- Persistenz: lokale Spielstand-Dateien, keine Datenbank
- Package Manager: npm (mit Node 26.11.1) und Cargo (mit Rust 1.98.1)

### Empfohlen (freigabefrei nutzbar)

- Werkzeuge mit Versionen siehe Abschnitt 7
- shadcn/ui – Oberflächen-Bausteine auf Basis von React und Tailwind (Version bei Einführung nach Abschnitt 15 belegen)
- Standard-Crates für Fehlerbehandlung und Logging im Kern (z. B. `thiserror`, `tracing`), Version bei Einführung belegen

### Explizit nicht erlaubt

- Material aus Airport CEO oder dessen Community-Mods (Code, Grafiken, Texte, Töne, Spielstände)
- Abhängigkeiten von Vertriebsplattformen im Spielkern (z. B. Steamworks)
- Abhängigkeiten mit Copyleft-Lizenz, die das Gesamtprojekt unter ihre Lizenz zwingen würden (GPL, AGPL)
- Tauri als Desktop-Hülle (unzuverlässige WebGL-Unterstützung unter Linux, ADR-002)
- Spiellogik in TypeScript: Regeln und Zustandsänderungen der Simulation gehören ausschließlich in den Rust-Kern (ADR-003)
- TypeScript 7.x als Hauptpaket, solange typescript-eslint es nicht unterstützt (Nachprüfung im Ablaufdaten-Register)

### Unterstützte Entwickler-Plattformen

| Aspekt | Linux (Ubuntu 24.04+ / Fedora 42+) | macOS 13+ (Apple-Chips, ADR-012) | Windows 11 (PowerShell oder Git Bash) |
|---|---|---|---|
| **Rust-Kern** | ✓ | ✓ | ✓ |
| **Präsentation (Electron/TypeScript)** | ✓ | ✓ | ✓ |
| **Hilfsskripte (`scripts/`)** | ✓ | ✓ | ✓ nur als Node-Skripte, keine Shell-Skripte |
| **Verpackung** | ✓ (AppImage, deb) | ✓ (dmg, arm64; unsigniert) | ✓ (NSIS) |
| **CI-Pipeline** | ✓ (GitHub-Hosted) | ✓ (GitHub-Hosted) | ✓ (GitHub-Hosted) |

Nicht unterstützt: 32-Bit-Windows und Linux armv7 (Electron 44 liefert keine Builds), macOS unter 13, Intel-Macs (ADR-012). Hilfsskripte sind Node-Skripte, damit alle drei Plattformen ohne Zusatzwerkzeuge laufen.

**Pflege-Regel:** Tabelle bei jedem Touch an `scripts/`, `package.json`, `Cargo.toml` (Top-Level-Dependencies) oder bei neuen Plattform-Blockern re-validieren; Verstöße im selben Commit korrigieren.

<!-- ANCHOR:architektur-grobstruktur -->
## 4. Architektur-Grobstruktur

Das Spiel ist aufgebaut wie eine Web-Anwendung mit Backend und Frontend, die beide lokal laufen. Der Rust-Simulationskern enthält die gesamte Spiellogik, läuft in festen Simulationsschritten in eigenen Threads und kennt keine Darstellung. Die TypeScript-Präsentation (Oberfläche, Spielfeld, Ton) erhält den sichtbaren Zustand je Bild aus dem Kern-Prozess (Electron-Utility-Prozess, ADR-009) und schickt Befehle des Spielers an den Kern. Inhalte (Flugzeugtypen, Airlines, Gebäude, Fahrzeuge) sind Daten, keine Programmlogik. Details in `architecture.md`.

**Module (Kurzübersicht):**

- Simulationskern (Rust) – Takt, Weltzustand, Befehlsverarbeitung, Ereignisverteilung
- Welt und Bau (Rust) – Raster, Etagen, Zonen, Räume, Bauaufträge, Bauarbeiter
- Wegfindung und Passagierführung (Rust) – Wegweiser-Prinzip, Beschilderung, Bodenmarkierungen
- Verkehr (Rust) – Straßenverkehr, Rollverkehr, Vorrangregeln, Verkehrssteuerung
- Flugbetrieb (Rust) – Flugpläne, Airlines, Verträge, Bahnen, Tower
- Abfertigung und Gepäck (Rust) – Turnaround-Services, Gepäckanlage, Kontrollen
- Personen (Rust) – Passagiere und Personal: Bedürfnisse, Verhalten, Schichten
- Wirtschaft und Management (Rust) – Finanzen, Führungskräfte, Forschung, Bewertungen
- Ereignisse (Rust) – Notfälle, Wetter, Tiere, Störungen
- Brücke (Rust/TypeScript) – Zustandspuffer und Befehlskanal zwischen Kern und Präsentation
- Spielfeld (TypeScript) – Draufsicht-Darstellung mit PixiJS, Kamera, Overlays
- Oberfläche (TypeScript) – Panels, Werkzeuge, Benachrichtigungen
- Audio (TypeScript) – Atmosphäre, Effekte, Durchsagen, Musik
- Plattform (TypeScript, Electron-Hauptprozess) – Fenster, Dateizugriff, Spielstände, Logs
- Inhalte und Mods (Rust/TypeScript) – Laden und Prüfen von Datenpaketen
- Lokalisierung (TypeScript) – Sprachpakete
- Benchmark und Leistungsüberwachung (Rust/TypeScript)

**Kommunikationsmuster:** Präsentation → Kern über einen Befehlskanal (Nachrichten); Kern → Präsentation über einen Zustandspuffer im Kern-Prozess, der je Bild per `MessagePort` an den Renderer übertragen wird (ADR-009), plus einen Ereignisstrom für Benachrichtigungen. Präsentation ↔ Plattform über die abgesicherte Electron-Schnittstelle (Preload, S-6); Plattform ↔ Kern-Prozess über die Nachrichten des Utility-Prozesses (S-8, ADR-032). Details und Reifegrade in `architecture.md`.

<!-- ANCHOR:externe-abhaengigkeiten -->
## 5. Externe Abhängigkeiten

### Services

Keine im Spiel. Das Spiel läuft lokal ohne Online-Zwang und ohne Konto.

| Service | Zweck | Authentifizierung | Ausfallverhalten |
|---|---|---|---|
| GitHub (Repository, Actions, Releases) | Code, CI, Vertrieb | Repository-Rechte | Kein Einfluss auf installierte Spiele; Entwicklung lokal weiter möglich |

### APIs

Keine externen APIs im Spiel.

<!-- ANCHOR:constraints -->
## 6. Constraints (operationalisierbar)

### Datenschutz

- Das Spiel erhebt und überträgt keine personenbezogenen Daten. → Regel: kein Netzwerkzugriff im Spiel außer einer ausdrücklich vom Spieler ausgelösten Aktion; keine Telemetrie.
- **Sicherheitsgrundriss (Modus 2 Schritt 4a):** entfällt – lokales Einzelspieler-Programm ohne Server, Konten oder personenbezogene Daten; Schutzbedarf „normal" ohne eigenen ADR.

### Sicherheit

- Mods werden nur als Datenpakete geladen. → Regel: Ausführbarer Mod-Code ist bis zur Entscheidung über Code-Mods (Abschnitt 11) nicht vorgesehen.
- Spielstände und Mod-Dateien sind nicht vertrauenswürdige Eingaben. → Regel: Laden mit Schema-Validierung; Fehler führen zu einer verständlichen Meldung statt zum Absturz.
- Electron-Härtung. → Regel: `contextIsolation` an, `nodeIntegration` im Renderer aus, Renderer in der Sandbox; Zugriff auf Dateisystem nur über eine schmale, typisierte Preload-Schnittstelle; keine entfernten Inhalte im Fenster.
- `unsafe` im Rust-Kern → Regel: nur mit Begründungskommentar `// SAFETY:` und Fahrplan-Referenz; clippy-Regel `undocumented_unsafe_blocks` aktiv.

### Performance

- **Referenzszenario:** 3 Terminalbereiche in U-Form, 2 Start- und Landebahnen, ca. 17 Gates, mehrere tausend Passagiere gleichzeitig, mehrere Gepäckanlagen. → Regel: Referenz-Spielstand im Repository, automatisierter Leistungstest.
- **Skalierungsziel:** mindestens 10.000 gleichzeitig simulierte Personen auf der Zielhardware. → Regel: Leistungstest mit 10.000 Personen.
- **Zielwerte:** Im Referenzszenario auf der Zielhardware mindestens 60 Bilder pro Sekunde; die Simulation hält auch bei höchster Spielgeschwindigkeit ohne Rückstand mit. → Regel: Leistungstest misst Bildrate und Rückstand der Simulationsschritte.
- **Bauen ohne Wartezeit:** → Regel: Eine Bauaktion ist im nächsten dargestellten Bild sichtbar; aufwendige Neuberechnungen laufen im Hintergrund weiter.
- **Langzeitstabilität:** → Regel: Dauertest über lange simulierte Spielzeit; Speicher und Rechenzeit pro Simulationsschritt dürfen nicht wachsen.
- **Oberfläche:** → Regel: Panels werden höchstens wenige Male pro Sekunde aktualisiert, lange Listen virtualisiert; die Oberfläche darf die Bildrate des Spielfelds nicht drücken.

### Plattform und Kompatibilität

- Windows 10/11 x64 und arm64, Linux x64 und arm64, macOS 13+ nur für Apple-Chips (arm64); kein Intel- und kein Universal-Build (ADR-012).
- Grafik über WebGL2. Leistungsnachweis in Phase 1 auf Windows und macOS; Linux bis Schritt 7.2 mit der Zusicherung „baut und startet im CI", Leistungsmessung mit gängigen Treibern (Intel, AMD, NVIDIA) in 7.2 oder früher durch Mitwirkende (ADR-011).
- Hardware-Untergrenze: integrierte Grafik, lauffähig, mit Benchmark-Empfehlung zur Kartengröße.
- Zielhardware (Referenz): Mittelklasse-PC mit 8 CPU-Kernen, 16 GB RAM und einer Mittelklasse-Grafikkarte der aktuellen Generation.
- Für Tests unter macOS steht ein Mac des Projektinhabers zur Verfügung.

### Compliance und Lizenz

- **Projektlizenz:** MIT für den Code; eigene Grafiken unter CC0.
- **Grafiken:** Spielgrafiken werden eigenständig als skalierbare SVGs erstellt, grundsätzlich KI-gestützt und mit eigener Designsprache; die bestehende Raster-/Atlas-Pipeline bleibt maßgeblich. Keine Übernahme oder Nachzeichnung fremder Spielgrafiken.
- **Audio:** Noch kein Anbieter entschieden. Zulässig sind nur eigene KI-Audioinhalte mit passenden Nutzungsrechten, CC0, kommerziell lizenzierte Inhalte oder eigene/beauftragte Aufnahmen und Kompositionen. Jeder später eingebundene Inhalt erhält eine nachvollziehbare Herkunfts- und Rechteangabe; Dateien mit abweichenden Bedingungen liegen in einem eigenen Verzeichnis mit Lizenzhinweis-Datei.
- **Erlaubte Abhängigkeitslizenzen:** MIT, BSD (2- und 3-Klausel), Apache-2.0, ISC, zlib, MPL-2.0, Unicode-3.0, BlueOak-1.0.0, 0BSD, Python-2.0, WTFPL (letzte vier seit ADR-019, gelten für ausgelieferte Teile und Werkzeuge gleichermaßen). → Regel: `cargo-deny` (Rust) und Lizenzprüfung für npm in der CI.
- **Ausgeschlossene Lizenzen:** GPL, AGPL und proprietäre Lizenzen, die Mitwirkende an ein Konto oder eine Lizenzvereinbarung binden.

### Methodik-Schwellenwerte

- **Methodikstand:** gezielte Übernahme aus Dev-Templates `e9bcc7c` (PR #70), freigegeben am 2026-11-05 als Option A / ADR-050. Vollständiges operatives Regelwerk bleibt `AGENTS.md`; `templates/` wird nicht ersetzt. Regeln 007–009 und die Eigentümerregel zu Abschlusscommits bleiben erhalten. Nachweise und Abweichungen: `docs/research/q.10-methodik-abgleich.md`.
- **Reaktiv-ADR-Schwellenwert:** maximal 20 % `[REAKTIV]`-Anteil über die letzten 10 ADRs (Klasse G).
- **Wucherungs-Schwelle:** Faktor 2 gegenüber dem ursprünglichen Schrittplan **und** mindestens 5 zusätzliche Schritte.
- **Vorläufig-zu-Belastbar-Verhältnis:** nach jeder UMSETZUNG-Phase soll mindestens ein `[VORLÄUFIG]`-Bestandteil der berührten Module auf `[BELASTBAR]` befördert sein, sonst Reflexion.
- **Codex-Modellklassen-Zuordnung:** Verbindlicher Ablauf in `AGENTS.md`, Abschnitt „Rollen- und Modellorchestrierung". Die Laufzeit bestimmt, welche Modelle verfügbar sind; Codex behauptet weder Modellwahl noch Kontingentdaten ohne Systemkontext.
  - **Routine-Klasse:** Luna für klar abgegrenzte, risikoarme Recherche- und Pflegearbeit.
  - **Ausführungsklasse:** Sol für freigegebene Umsetzung, Tests, Dokumentation, Commits und CI-Nachverfolgung.
  - **Entscheidungsklasse:** Astra mit hoher Denktiefe für Architektur, Datenmodell, Sicherheit, Compliance und schwer umkehrbare Trade-offs; Ergebnis ist eine Vorlage für die Freigabe des Projektinhabers.
  - **Interaktionsklasse:** Terra für erforderliche Bildschirm-, Browser- oder visuelle Prüfungen, nicht für Architektur- oder Kernentscheidungen.
  - **Delegation:** nur für unabhängige Analyse, Gegenprüfung oder klar getrennte Routinearbeit; keine parallele Bearbeitung derselben Dateien. Codex koordiniert und protokolliert tatsächliche Modellklassen und Delegationen im Logbuch.
  - **Grenze der Sessiongröße und Kontingente:** ausschließlich nach verlässlicher Anzeige der jeweiligen Codex-Laufzeit dokumentieren; andernfalls `unbestimmbar`.

### Belegte Codex-Fähigkeiten (2026-11-05)

- **Oberfläche:** Codex-Desktop-App, lokaler Checkout auf macOS, gemäß Laufzeitkontext. Keine Cloud-Installation als Voraussetzung angenommen.
- **Aktives Hauptmodell:** Codex aus dem Systemkontext; exakte Modellvariante und Klasse nicht verlässlich benannt. Keine Modell-Abfrage angeboten. Kein behaupteter Wechsel des Hauptmodells.
- **Unteragenten:** Modellüberschreibung und `fork_turns=none` angeboten; unabhängige nur lesende Astra-Prüfungen tatsächlich ausgeführt, Fehlerproben bestanden (Q.10-Bericht). Ergebnis bleibt an Prüfstand und Umfang gebunden.
- **Routineabgabe:** kein Vergleichsprobelauf zur Kostenersparnis durchgeführt; keine Preis-/Kontingentmessung, daher keine wirtschaftliche Delegation als belegt behaupten.
- **Git/GitHub:** lokaler Git-Zugriff und verbundene GitHub-Lesewerkzeuge beobachtet; Shell-Netzwerk und Schreibzugriff auf `.git` erfordern in dieser Sitzung Sandbox-Eskalation. Das ersetzt keine fachliche Freigabe. Push-/PR-/CI-Nachweise werden gesondert am Abschlusscommit geführt.
- **Einrichtung:** vorhandene Werkzeuge vor Nutzung aktivieren; aktueller Bereitschaftstest nach Runbook. Fähigkeiten nach Umgebungs-/Werkzeugwechsel erneut prüfen. Keine allgemeine Verhaltensabnahme dieser Desktop-Oberfläche aus einem Cloud-Prüfbericht ableiten.

<!-- ANCHOR:code-standards-und-qualitaetsziele -->
## 7. Code-Standards und Qualitätsziele

Pflichtkategorien nach `AGENTS.md`, Abschnitt „Qualität und Nachweise". Werkzeugversionen nach derselben Versionsregel wie Abschnitt 3 (Verifiziert: 2026-10-13).

### Tool-Festlegung pro Sprache

#### Rust (Simulationskern)

- **Linter:** `cargo clippy --all-targets -- -D warnings`
- **Formatter:** `rustfmt` (Prüfung mit `cargo fmt --check`)
- **Type-Checker:** Rust-Compiler; `RUSTFLAGS="-D warnings"` in CI
- **Security-Scanner:** `cargo-deny` 0.20.2 (Advisories, Lizenzen, Herkunft der Crates); `unsafe` nach Abschnitt 6
- **Dependency-Audit:** `cargo deny check advisories`, zusätzlich Dependabot
- **Test-Runner:** `cargo test`; Coverage mit `cargo-llvm-cov` 0.9.1; Benchmarks unter `core/benches/`
- **Naming-Konvention:** Rust-Standard (snake_case für Funktionen und Variablen, UpperCamelCase für Typen)

#### TypeScript (Präsentation und Plattform)

- **Linter:** ESLint 10.9.1 mit typescript-eslint 8.70.1 (typbasierte Regeln), `--max-warnings 0`
- **Formatter:** Prettier 3.9.10
- **Type-Checker:** `tsc --noEmit` (TypeScript 6.0.3) mit `strict` und `noUncheckedIndexedAccess`
- **Security-Scanner:** CodeQL über GitHub Actions; Electron-Härtung aus Abschnitt 6 als Lint- und Testprüfung
- **Dependency-Audit:** `npm audit --audit-level=high`, zusätzlich Dependabot
- **Begleitpakete (ADR-018):** `@types/node` 24.19.2 (Node 24 in Electron 44), `@eslint/js` 10.0.1, `@vitest/coverage-v8` 5.0.4, `@playwright/test` 1.62.1 — Verifiziert: 2026-10-13, Quelle: npm
- **Lizenzprüfung npm:** eigenes Skript `scripts/check-licenses.mjs` gegen die erlaubten Lizenzen aus Abschnitt 6 (ADR-018)
- **Test-Runner:** Vitest 5.0.4 mit Coverage (v8); Playwright 1.62.1 für Ende-zu-Ende-Tests der Electron-Anwendung (Electron-Unterstützung von Playwright ist „experimentell", Version exakt pinnen)
- **Naming-Konvention:** camelCase für Variablen und Funktionen, PascalCase für Typen und React-Komponenten

#### Markdown (Dokumentation)

- **Linter:** PyMarkdown 0.9.41 über pre-commit; die Konfiguration steht in `.pymarkdown.yaml` und übernimmt die bisherigen bewussten Ausnahmen für Zeilenlänge und Tabellenspalten sowie die HTML-Anker-Struktur

### Warnungs-Bestand

Default: Warnungen sind Fehler (clippy `-D warnings`, ESLint `--max-warnings 0`, `tsc` strict). Abweichungen nur als benannte Ausnahme in der Tabelle.

| Quelle | Mittel des Werkzeugs | Obergrenze / benannte Ausnahme | Stand vom | Fahrplan-Schritt |
|---|---|---|---|---|
| cargo-deny `bans`, doppelte Crate-Versionen | `skip` in `deny.toml` | benannte Ausnahme: `syn@2.0.119` (nur über ts-rs-macros 12.0.1 hinter dem Feature `ts`; serde nutzt syn 3) | 2026-10-13 | Q.1 (prüfen, ob ts-rs auf syn 3 umgestellt hat) |
| cargo-deny `bans`, doppelte Crate-Versionen | `skip` in `deny.toml` | benannte Ausnahme: `miniz_oxide@0.8.9` (nur über png 0.18.1 im Werkzeug-Crate `tools/assets`, ADR-033; der Spielstand nutzt 0.9.1) | 2026-10-19 | Q.1 (prüfen, ob png auf miniz_oxide 0.9 umgestellt hat) |

**Warnungsquellen ohne Schalter:** Hinweise der CI-Plattform zu Action-Versionen und Runner-Images (Annotationen im Lauf); Bündelgrößen-Warnungen von Vite; Abkündigungshinweise von electron-builder und npm (`npm warn deprecated`, Ablaufdaten-Register, Q.1). Bekannter Bestand (Stand 2026-10-13, Release-Lauf 38440601610): npm „install scripts not yet covered by allowScripts" für electron-winstaller und fsevents (Skripte laufen nicht; Bau und Tests grün; Prüfung in Q.1); electron-builder „asar usage is disabled" (Muster aus den Spikes, Entscheidung mit der Signatur in 7.1); „default Electron icon is used" behoben in 2.10 (eigenes Symbol `build/icon.png`, lokaler Paketbau ohne den Hinweis am 2026-10-19). `npm audit --audit-level=high` ist am 2026-11-05 grün (Security-Lauf 42039133699); es meldet 15 moderate `minimatch`-Befunde über electron-builder und ESLint statt zuvor 25, deren vorgeschlagene Korrektur jeweils einen Breaking-Downgrade erzwingen würde. Die beobachtete Obergrenze sinkt auf 15; Nachprüfung Q.1. Der Rustup-Hinweis „default toolchain implicitly overridden“ bei `cargo install` ist unverändert auch im Main-Lauf 41881621704 vorhanden; kein neuer Befund in Q.10, Nachprüfung Q.1.

### Durchsetzungsmechanismen

- **Pre-Commit-Hook-Framework:** `pre-commit` (Python-Framework, sprachübergreifend für Rust, TypeScript und Markdown). Abweichend vom ursprünglichen Plan husky + lint-staged, weil husky seit 2024 keine Version mehr veröffentlicht hat und `pre-commit` Rust-Hooks ohne Node einbindet (ADR-002).
- **Konfigurationsdatei:** `.pre-commit-config.yaml`
- **CI-Plattform:** GitHub Actions
- **Workflow-Dateien (Klasse G):** `.github/workflows/ci.yml` (Prüfungen auf Linux, Windows, macOS), `security.yml` (CodeQL, Audits, wöchentlich), `release.yml` (Builds bei Tag `v*`)
- **Trigger:** `push` auf `main`, `pull_request` auf `main`, `workflow_dispatch` von Hand (seit Q.5, ADR-043; vorher `push` auf alle Branches). Bei reinen Doku-Änderungen (`docs/`, `*.md`) auf einem Stand mit bestandenen Checks laufen nur „Änderungsart“ und „Dokumentation“, die übrigen Jobs melden übersprungen (`scripts/ci-changes.mjs`)
- **Verpflichtende CI-Gates (Merge-Block bei Rot):**
  - Lint (clippy, ESLint, PyMarkdown)
  - Format-Check (rustfmt, Prettier; kein Auto-Fix in CI)
  - Type-Check (Compiler, tsc)
  - Security-Scan (cargo-deny, CodeQL)
  - Dependency-Audit (Schwellenwert: high)
  - Tests inklusive Coverage-Mindestwert
  - Kern-Benchmark „Tick mit 10.000 Personen" (seit Schritt 2.2, ADR-022: rot bei Mittelwert > 1 ms oder p99 > 4 ms)
  - Prüfung der erzeugten TypeScript-Typen gegen die Rust-Typen (seit Schritt 2.2, ADR-022, im Job „Rust Lint & Format")
  - Prüfung der erzeugten JSON-Schema-Dateien der Datenpakete gegen die Rust-Typen (seit Schritt 2.4, ADR-025, im Job „Rust Lint & Format")
  - Wegweiser-Benchmark im Referenz-Terminal (seit Schritt 2.3, ADR-023, im Job „Kern-Benchmark": rot bei Neuberechnung > 4 s oder Schritt p99 > 4 ms)
  - Dauerbau-Benchmark (ab Schritt 3.1a, ADR-041, im Job „Kern-Benchmark“: rot bei mehr als 8 s zwischen zwei Übernahmen der Wegweiser oder mehr als einer laufenden und einer wartenden Neuberechnung, drei Feldsätzen bzw. zwei Schnappschüssen)
  - Leistungstest Referenzszenario (ab Phase 4, sobald das Referenzszenario baubar ist)
- **Branch-Protection auf `main`:** alle Pflicht-Gates grün; Force-Push gesperrt (einzurichten in Schritt 2.1).
- **Seit Schritt 2.1** laufen alle Code-Jobs bei jedem Push (ADR-018): Rust (fmt, clippy, cargo-deny, Tests auf drei Plattformen, Coverage Kern ≥ 85 % und gesamt ≥ 70 %), TypeScript (ESLint, Prettier, tsc, npm audit, Lizenz-Skript, Vitest mit Coverage auf drei Plattformen) und der Electron-Rauchtest auf drei Plattformen; die Brücken-Crate hat keine cargo-Tests und wird über den Rauchtest geprüft.

### Coverage-Mindestwerte

- **Globaler Mindestwert:** 70 % Lines
- **Kritische Pfade:** Rust-Simulationskern (alle Kern-Module): 85 % Lines
- **Ausnahmen:** Spielfeld-Darstellung und Audio (schwer automatisiert testbar); dafür Playwright-Prüfungen und manuelle Prüfschritte im Fahrplan

### Commit-Lint

- **Tool:** nicht aktiv, Begründung: Commit-Format nach `AGENTS.md`, Abschnitt „Git und Pull Requests", wird über die DoD geprüft.
- **Erlaubte Typen:** Bereichs-Präfixe nach `AGENTS.md`, Abschnitt „Git und Pull Requests"
- **Branch-Präfixe:** wie `AGENTS.md`, Abschnitt „Git und Pull Requests"; zusätzlich: keine
- **Historischer Branch-Bestand:** Frühere Cloud-Sessions konnten Namen wie `claude/<zufallsname>` vergeben (z. B. PR #1 bis #3). Für neue Codex-Arbeit gelten ausschließlich die Branch-Regeln aus `AGENTS.md`.

### Editor-Integration (empfohlen, nicht erzwungen)

- **EditorConfig:** `.editorconfig` im Repo-Root (ab Schritt 2.1)

<!-- ANCHOR:betrieb-und-deployment -->
## 8. Betrieb und Deployment

- **Deployment-Ziel:** GitHub Releases mit fertigen Builds für Windows, Linux und macOS (electron-builder)
- **CI/CD:** GitHub Actions; `release.yml` baut bei Tag `v*` alle drei Plattformen und legt einen Release-Entwurf an
- **Umgebungen:** lokal → Release-Kandidat (Vorabversion auf GitHub) → Release
- **Monitoring:** keines im Spiel; Leistungsdaten nur lokal (Benchmark, Leistungsanzeige)
- **Logging-Level Default:** `INFO` in Releases, `DEBUG` in Entwicklungs-Builds; Logdatei lokal beim Spieler
- **macOS-Signatur:** vorerst unsigniert; Entscheidung über Signatur (Kosten im Rahmen unten) vor Phase 7
- **Vertretung:** offen bis zum Deployment-Gate vor dem ersten öffentlichen Release (Phase 7)
- **Notfall-Handbuch:** `docs/onboarding-runbook.md` Abschnitt „Notfall"; noch nicht erprobt
- **KI im Betrieb:** Codex-Laufzeit des Projektinhabers; Modellverfügbarkeit und Kontingente ausschließlich nach der jeweiligen Laufzeitanzeige. Rückfallweg ohne KI: Entwicklung pausiert, das veröffentlichte Spiel ist unabhängig.
- **Zugriff der KI auf die Produktion:** kein Zugriff auf Spielerrechner; im Repository Schreibrechte über Codex im Rahmen der Laufzeitrechte; Releases nur nach Freigabe
- **Unbeaufsichtigtes Handeln der KI:** nein

### Ablaufdaten-Register

| Was | Ablauf / Lebensende | Vorlauf | Quelle | Fahrplan-Schritt |
|---|---|---|---|---|
| Electron 44 | 2027-03-02 | 2 Monate | releases.electronjs.org/schedule | Wiederkehrender Schritt „Electron-Update" (Fahrplan, Querschnitt Q.1) |
| Node.js 26 (Werkzeuge) | 2029-04-30 | 6 Monate | nodejs/Release schedule.json | – |
| Node.js 24 (in Electron 44 enthalten) | 2028-04-30 | – | nodejs/Release schedule.json | folgt mit Electron-Update |
| Rust 1.98.1 | rollierend, 6-Wochen-Takt | bei jedem Electron-Update mitprüfen | RELEASES.md | Q.1 |
| TypeScript 7 / typescript-eslint | Nachprüfung 2027-01-13 (Unterstützung durch typescript-eslint?) | – | typescript-eslint#10940 | Q.1 |
| ESLint 10 | Lebensende „TBD" | Nachprüfung bei jedem Q.1 | eslint.org/version-support | Q.1 |
| Playwright Electron-Unterstützung | experimentell, keine Frist | – | playwright.dev/docs/api/class-electron | Q.1 |
| Übrige npm-Werkzeuge und Crates (ohne formale Richtlinie) | Nachprüfung 2027-04-13 | – | npm, crates.io | Q.1 |
| Runner-Image `ubuntu-latest` → Ubuntu 26 | ab 2026-10-19 (Umstellung durch GitHub, schrittweise); Lauf 39188204304 am 2026-10-19 02:04 UTC noch auf Ubuntu 24.04.5 (Image `ubuntu-24.04` 20261012) | – | CI-Annotation, actions/runner-images#14748 | Q.1 (ersten Lauf auf Ubuntu 26 beobachten) |
| Node 20 in GitHub Actions (abgekündigt) | behoben am 2026-10-13: pre-commit/action ersetzt | – | CI-Protokoll, GitHub-Changelog 2025-09-19 | – |
| WebAssembly-Threads mit stabilem Rust (`atomics`, threadfähige Standardbibliothek ohne `build-std`) | Nachprüfung 2027-01-02, danach bei jedem Q.1 | – | rust-lang/rust RELEASES.md, wasm-bindgen-Doku | Q.2 |
| Abgekündigte Unterpakete von electron-builder 26.16.1 (inflight 1.0.6, rimraf 2.6.3, glob 7.2.3, boolean 3.2.0; Hinweise bei `npm install`) | keine Frist, Nachprüfung bei jedem Q.1 | – | npm-Installationsprotokoll 2026-10-13 | Q.1 (electron-builder-Version prüfen, ob die Unterpakete ersetzt sind) |
| Automatische Toolchain-Installation durch `rustup show` (abgekündigt) | behoben am 2026-10-19: `rustup toolchain install` in `ci.yml`, `release.yml`, `security.yml` (ADR-035) | – | CI-Protokoll Lauf 39290398392, rust-lang/rustup#4836 | Q.3 |
| Claude-Kontingent | rollierendes 5-Stunden-Fenster („five_hour“) und 7-Tage-Fenster („seven_day“), Zurücksetz-Zeitpunkt je Session über `get_session`; am 2026-10-13 17:46 UTC 7-Tage-Fenster mit Status `allowed_warning`, Zurücksetzen 2026-10-18 08:00 UTC | – | Laufzeitumgebung, geprüft 2026-10-13 | – (kein Fristablauf) |

### Kosten

- **Kostenrahmen:** bis 50 € im Monat für Betrieb, Werkzeuge und Dienste, ohne das bestehende KI-Abo (Antwort vom 2026-10-13). Kosten werden nur nach Freigabe eingegangen.
- **Kostenregister:** nicht geführt; Posten stehen in der Tabelle unten.

| Posten | Art (laufend / einmalig / KI-Verbrauch) | Betrag je Monat | Stand vom | Entscheidung nötig ab |
|---|---|---|---|---|
| GitHub (öffentliches Repo, Actions) | laufend | 0 € | 2026-10-13 | private Nutzung oder Actions-Limits |
| Codex-/KI-Zugang | KI-Verbrauch | außerhalb des Rahmens | 2026-11-04 | – |

<!-- ANCHOR:entscheidungsbefugnisse -->
## 9. Entscheidungsbefugnisse

- **Freigabe-Entscheidungen trifft:** der Projektinhaber (GitHub: Paddel87)
- **Rollen:** Der Projektinhaber ist Auftraggeber, Visionär und Qualitätsprüfer; Codex trägt die technische Umsetzung und Bewertung und legt freigabepflichtige Entscheidungen vor. Die Modellrollen stehen verbindlich in `AGENTS.md`, Abschnitt „Rollen- und Modellorchestrierung".
- **Kommunikationskanal für Freigaben:** direkt im Chat bzw. in der Codex-Session, bevorzugt mit anklickbaren Antwortoptionen (Spracheingabe)
- **Reaktionszeit-Erwartung:** asynchron, keine harte Antwortzeit

<!-- ANCHOR:repository-regeln -->
## 10. Repository-Regeln

- **Repository:** github.com/PatSchCode/OpenAirside (öffentlich; aktueller `origin`, früher Paddel87)
- **Hauptbranch:** `main`
- **Push-Regel:** Initialisierung direkt auf `main`; ab Schritt 2.1 Arbeit auf Feature-Branches, Merge nach grüner CI
- **Sessionende-Commits (Festlegung des Projektinhabers vom 2026-10-13):** Commits zum Sessionende, die nach dem Merge des Schritt-PR entstehen, bekommen keinen eigenen PR. Sie bleiben auf dem Arbeits-Branch und gehen mit dem PR des nächsten Schritts nach `main`. Die nächste Session übernimmt diese Commits auf den aktuellen `main`, statt den Branch ohne sie neu aufzusetzen.
- **Schutzregeln:** keine Force-Pushes auf `main`; Branches nach Merge löschen
- **Methodik-Vorlagen:** `templates/` stammt aus dem Template-Repo Dev-Templates und bleibt unverändert im Repo
- **Umgebungsregister:** `docs/dev-prod-unterschiede.md` führt bewusste Unterschiede zwischen Entwicklungsbetrieb und gepackter Anwendung samt Grenzen lokaler Nachweise.

<!-- ANCHOR:offene-grundsatzfragen -->
## 11. Offene Grundsatzfragen

- **Betriebsart des Rust-Kerns** – entschieden in ADR-009 (napi-rs im Utility-Prozess); WebAssembly mit Threads wird in Q.2 neu bewertet
- **Umfang der Mod-Unterstützung** (nur Datenpakete oder auch ausführbarer Code) – Entscheidung in Schritt 6.1 vor der Umsetzung des Mod-Systems

<!-- ANCHOR:glossar -->
## 12. Glossar (projektspezifische Begriffe)

- **Säule:** historische Herkunftsmarkierung aus ADR-046; seit ADR-047 keine Zulassungsbedingung mehr.
- **Funktionale Referenz:** abstrahierte Spielprinzipien in `funktionsinventar.md` und `modernisierung.md`, verbindlich für Umfang und Abgleich nach Regel-004, niemals als Implementierungs- oder Gestaltungsvorlage.
- **Funktionsabgleich:** Prüfung auf gleichwertige, eigenständige Abdeckung der Referenzprinzipien; keine Identität mit einem fremden Werk und keine Übernahme konkreter Ausgestaltung.
- **Kern / Kandidat (in `modernisierung.md`):** verbindliche Priorisierungskategorien nach ADR-006 und ADR-047.
- **Referenzszenario:** der in Abschnitt 6 beschriebene große Flughafen als Maßstab für Leistung.
- **Zielhardware / Untergrenze:** Rechner, für den optimiert wird / Rechner, auf dem das Spiel mindestens lauffähig sein muss.
- **Simulationskern:** der Rust-Teil mit der gesamten Spiellogik.
- **Präsentation:** der TypeScript-Teil mit Oberfläche, Spielfeld und Ton.
- **Brücke:** Zustandspuffer und Befehlskanal zwischen Simulationskern und Präsentation.
- **Wegweiser-Prinzip:** Wege werden je Ziel einmal für die ganze Karte berechnet; Personen folgen den Wegweisern, statt einzeln zu suchen.
- **Passagierführung:** Schilder und Bodenmarkierungen, mit denen der Spieler die Wegweiser beeinflusst.
- **Rollweg-Knoten:** vom Spieler gezogene Mittellinien auf Rollwegen, entlang derer Flugzeuge rollen.
- **Verkehrssteuerung:** automatisches System in der Rolle von Tower und Rollkontrolle, das Rollrouten zuweist und Konflikte nach der Vorrang-Rangfolge löst.
- **Simulationsschritt (Tick):** fester Zeitschritt, in dem die Simulation ihren Zustand fortschreibt, unabhängig von der Bildrate.
- **Zelle:** kleinste Einheit des Weltrasters, 2 m × 2 m (ADR-020); Gebäude, Straßen, Vorfeld, Rollwege und Bahnen liegen im selben Raster.
- **Block:** 32 × 32 Zellen einer Etage; Speichereinheit für Raster und Wegweiser, existiert nur, wo gebaut bzw. begehbar ist (ADR-020).
- **Wegenetz:** aus den Bauten abgeleitetes Netz aus Fahrspuren, Rollweg-Knoten und Bahnen, auf dem Fahrzeuge und Flugzeuge fahren.
- **Spieltag:** 24 Spielstunden; dauert bei 1× 72 Minuten, bei 3× 24 Minuten (Tick = 1/3 Spielsekunde, ADR-020).
- **PAX:** Passagiere.

---

**Pflegehinweis:** Änderungen an Status, Stack oder Constraints sind nach `AGENTS.md` freigabepflichtig und erzeugen einen ADR-Eintrag. Statuswechsel ziehen README-Badge- und CHANGELOG-Updates nach sich.
