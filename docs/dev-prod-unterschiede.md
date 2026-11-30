# Bewusste Unterschiede zwischen Entwicklung und gepackter Anwendung

Stand: 2026-11-30, Q.10 / ADR-050 und Linux-Grafikpfad nach ADR-055.
OpenAirside ist eine lokale Desktop-Anwendung. „Produktion“ meint hier das
gepackte Programm, keinen Serverbetrieb.

| Unterschied | Entwicklung | Gepackte Anwendung | Was bleibt lokal unentdeckt? / Nachweis |
|---|---|---|---|
| Entwicklerwerkzeuge | zugelassen | deaktiviert | Ein Test im Entwicklungsmodus belegt die Sperre im Paket nicht; `app/src/main/main.ts:445`, `security.ts:29`, vorhandener Security-Unit-Test |
| Logschwelle | debug | info | Debugmeldungen können Release-Diagnosen verdecken; `app/src/main/main.ts:431`, Laufprüfung im Paket erforderlich |
| Dateibestand | Workspace enthält Quellen, Tests und Hilfsdateien | Paketliste enthält dist, natives Modul und content, keine dist-Sourcemaps; asar aus | Fehlende Paketdateien und Paketpfade brauchen gepackten Rauchtest; `package.json` build.files; vorhandene plattformübergreifende Release-/Rauchtests sind getrennt zu belegen |
| Installation und Plattform | Start im vorhandenen Checkout | dmg/NSIS/AppImage/deb mit plattformspezifischem Verhalten | Signatur, Sandbox und Start nach Installation werden durch Unit-Tests nicht belegt; macOS vorläufig ad-hoc signiert, `hardenedRuntime: false` nach bisheriger Entscheidung, Phasenschritte 7.1/7.2 |
| Verfügbarer Grafikpfad (3.2, ADR-055) | Linux-E2E startet Chromium mit ANGLE/SwiftShader; die Terminallektion prüft den tatsächlichen Renderer | Anwendung verlangt WebGL2 und zeigt bei fehlendem Kontext eine lokalisierte Startmeldung; Software-Flags werden ausschließlich durch Linux-E2E gesetzt | Die gemeinsamen E2E-Tests verwenden den Softwarepfad für Entwicklungs- und Paket-Builds unter Linux. Er belegt keine Hardwaretreiber oder Linux-Grafikleistung. [ADR-055](decisions/ADR-055.md) |

Beide Betriebsarten nutzen gehärtete Renderer-Einstellungen und Dateien im
Electron-Datenordner. Q.10 führt keinen neuen Sicherheitsstandard ein und
belegt keinen erneuten Paketlauf. Neu entdeckte Unterschiede im selben Commit
hier ergänzen; Secrets nur als Vorhandensein, niemals als Werte dokumentieren.
