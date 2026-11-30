# 3.11 – Suche ohne Schilder, Feinwege und Zielgrenze

Messung am 2026-11-30 auf dem Spielcode von `3e0987c`, Linux x86-64,
AMD EPYC 9V74, Containerquote 2 vCPU, Rust 1.98.1, Release-Profil.
[Anforderungen FR-017/018](../../docs/requirements.md) und
[ADR-004](../../docs/decisions/ADR-004.md),
[ADR-010](../../docs/decisions/ADR-010.md) sowie
[ADR-037](../../docs/decisions/ADR-037.md) bilden den Rahmen.

## Messung

Das bestehende Terminal erzeugt auf der kleinsten Layoutgröße von 256²
in einer 512²-Karte 36 gemeinsame Ziele, darunter 17 Gates, 8
Check-in-Gruppen, 3 Gruppen für Toiletten und Läden, Gepäckbänder und
Zugänge. Für den Vergleich ergänzen wir 16 hypothetische Personalgruppen,
etwa für 8 Check-ins, 2 Kontrollbereiche, 4 Gate-Gruppen und 2
Dienstbereiche. Die zusätzlichen Zielzellen liegen im gleichen Raster
und sind verteilt. Der 255er-Lauf ist ein Grenztest mit weiteren
Einzelzellen. Er steht nicht für einen ausgestatteten Flughafen.
Der produktive Zielkatalog lehnt das 256. Ziel mit `TooMany` ab.

| Hauptfeldsatz | Nutzdaten der Richtungen | Aufbau, Median aus 3 Läufen bei 2 Threads |
|---|---:|---:|
| 36 Ziele | 6,05 MiB | 163 ms |
| 52 Ziele | 8,73 MiB | 305 ms |
| 255 Ziele | 42,83 MiB | 1.091 ms |

Jeder Lauf umfasst 176.128 Richtungsbytes je Ziel. Die Angaben erfassen
die Nutzdaten des Hauptfeldsatzes. Topologie, temporäre Aufbaupuffer,
Bauarbeiterfelder und mehrere gleichzeitig lebende Feldsätze kommen hinzu.

| Operation | Median bei 10.000 Anfragen | p99 bei 10.000 Anfragen |
|---|---:|---:|
| Richtung aus dem bestehenden Wegweiser lesen | 0,033 ms | 0,104 ms |
| Einen anderen zulässigen Abzweig samt Rückweg prüfen | 0,311 ms | 0,549 ms |
| Lokalen Feinweg abfragen und Schritt auf Zulässigkeit prüfen | 0,168 ms | 0,350 ms |

Ein lokales Feld für ein Ziel in 8 × 8 Zellen benötigt 64 Richtungsbytes.
Der Aufbau dauerte im Mittel 1,30 µs. Die Mikrotests verwenden 64
wiederverwendete Startzellen, einen geteilten Feldsatz und 95 gewertete
Durchläufe. Alle 64 Feinwege enden im Ziel. Die Suchprobe erreicht nach
einem reversiblen Abstecher aus allen 64 Startzellen das gemeinsame Ziel,
mit zwei zusätzlichen Schritten je Start. Die Werte messen weder einen
vollständigen Spieltakt mit neuer Logik noch die Leistung auf der
Referenzhardware. Die Trefferquote getesteter Abzweige beschreibt
ausschließlich diese Anfangsbedingungen.

Der unveränderte Produktionsbenchmark auf dem 768²-Terminal mit 64
Zielen und 10.000 Personen meldet 2.727 ms medianen Feldaufbau und
1,417 ms p99 im Simulationstakt bei laufender Neuberechnung. Das Maximum
eines Takts lag bei 48,465 ms. Die bestehenden Bench-Grenzen von 4.000 ms
Aufbau und 4 ms p99 sind erfüllt. Die Mikrozeiten lassen sich wegen
unterschiedlicher Caches und Parallelität nicht darauf addieren.

## Ergebnis für 3.3

- Gemeinsame Wegweiser mit Zugang je Zielgruppe beibehalten. Schilder und
  Markierungen geben an Entscheidungspunkten den direkten Weg vor.
  Ohne Hinweis kann eine Person eine zulässige Alternative versuchen.
  Den Suchaufwand pro Entscheidung begrenzen und bei fehlender Alternative
  oder ausgeschöpftem Budget zur gemeinsamen Zielroute zurückkehren.
  Bei einem tatsächlich unerreichbaren Ziel den Diagnosezustand melden.
- Feinwege auf einen kleinen Bereich ab dem gemeinsamen Ziel begrenzen.
  Feld je Bereich, Endpunkt, Zugangsprofil und Rasterrevision teilen.
  Bei Rasteränderung verwerfen und die aktuelle Begehbarkeit vor dem
  Schritt prüfen. Bei fehlendem Feinweg zur Zielgruppe neu orientieren
  oder einen blockierten Einzelplatz melden. Stations- und
  Warteschlangengeometrie bleibt in der bestehenden Verantwortung.
- Die Grenze von 255 Gruppenzielen bleibt bestehen. Die 52 Ziele der
  Messannahme lassen 203 Plätze frei. Einzelplätze zählen als lokale
  Endpunkte. Für größere Flughäfen in 4.1 echte Zielgruppen zählen und
  Speicher, überlappende Neuberechnung und Takt gemeinsam messen.

Beide Ansätze konkretisieren das bestehende Wegweiser-Prinzip. Diese
Erkundung erfordert keine Fortschreibung von ADR-004 oder ADR-010.
3.3 muss Wegezeit mit und ohne Schilder, Zulässigkeit bei Umbauten und
10.000 Personen im integrierten Takt prüfen. Falls die Umsetzung neue
persistente Personenfelder oder einen öffentlichen Vertrag benötigt,
die konkrete Änderung vor Produktcode vorlegen.

## Reproduzieren

Im Repository-Root eines Linux-Checkouts die Probe vorübergehend als
Cargo-Beispiel einhängen. Sie verändert weder Produktquellen noch
Spielstände. Die Fixture und der Seed sind fest, Laufzeiten variieren je
Host. Exit 0 bedeutet bestandene Proben, eine fehlgeschlagene Assertion
beendet den Lauf mit Fehler.

```bash
mkdir -p core/examples
ln -s ../../spikes/3.11-suche-feinwege/probe.rs core/examples/explore_311.rs
trap 'unlink core/examples/explore_311.rs' EXIT
cargo run --release --locked -p openairside-core --example explore_311
cargo bench --locked -p openairside-core --bench flowfield
```
