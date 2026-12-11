# Architecture

<!-- Systemarchitektur von OpenAirside. Lebendes Dokument, Stand Initialisierung (Modus 2) 2026-10-13.
     Klasse G: ein Hauptdokument; Auslagerung in architecture-<modul>.md, sobald > 500 Zeilen
     oder > 5 Module eigene detaillierte Schnittstellen haben (ADR-001).
     Änderungen an [BELASTBAR]-Bestandteilen sind freigabepflichtig (AGENTS.md, Autonomie und Freigaben); rein additive,
     rückwärtskompatible Ergänzungen von Schnittstellen nach Regel-008 ohne ADR (ADR-036).
     Abschnitt 4 ausgelagert nach architecture-schnittstellen.md (ADR-036). -->

<!-- ANCHOR:reifegrad-system -->
## 0. Reifegrad-System

Jedes Modul, jede Schnittstelle und jede Architektur-Aussage trägt einen der folgenden Marker:

- `[BELASTBAR]` – Entscheidung getroffen, durch Umsetzung validiert oder durch ADR fixiert. Änderung ist freigabepflichtig und erzeugt einen ADR. Ausnahme: rein additive, rückwärtskompatible Ergänzungen einer Schnittstelle nach Regel-008 (ADR-036) stehen im Änderungsprotokoll von `architecture-schnittstellen.md`.
- `[VORLÄUFIG]` – Entwurfshypothese, plausibel aber nicht durch Umsetzung validiert. Darf in der Implementierung verfeinert werden, jede Verfeinerung wird hier mit Datum vermerkt. Wird nach Validierung auf `[BELASTBAR]` befördert.
- `[OFFEN]` – bewusst nicht entschieden. Kein Code in Bereichen, die davon abhängen, bevor die Lücke geschlossen ist.

**Beförderungsregel:** von `[VORLÄUFIG]` auf `[BELASTBAR]` durch funktionierende Implementierung oder ADR, jeweils mit Datum und Begründung am Eintrag.

Seit ADR-050 verlangt eine neue Beförderung zusätzlich einen unabhängigen Architektur-Code-Abgleich ohne offene hohe oder mittlere Befunde. Bestand wird damit nicht rückwirkend als geprüft erklärt. Eine nötige Rückstufung erfolgt weiterhin ausdrücklich per ADR. Letzter Abgleich je Modul und offene Befunde stehen in der Tabelle bei Abschnitt 9.

**Rückstufungsregel:** `[BELASTBAR]` nur per ADR zurückstufbar. Stille Rückstufung ist verboten.

**Besonderheit der Initialisierung:** Der Stack (ADR-002) war unter der Bedingung des Leistungsnachweises in Phase 1 entschieden. Der Nachweis ist mit Auflagen erbracht (ADR-014, 2026-10-13); Stack, Pattern, Betriebsart, Datenmodell und Wegweiser-Prinzip sind seitdem `[BELASTBAR]`. Module und Schnittstellen bleiben `[VORLÄUFIG]`, bis ihre eigene Umsetzung sie belegt.

**Reifegrad vor Umsetzungsschritten (Regel-007, ADR-016):** Grundsatzentscheidungen und jede Schnittstelle, die ein Umsetzungsschritt nutzt oder umsetzt, müssen vorher `[BELASTBAR]` sein; Module dürfen `[VORLÄUFIG]` in ihre erste Umsetzung gehen.

<!-- ANCHOR:ueberblick -->
## 1. Überblick

OpenAirside ist ein lokal laufendes Desktop-Spiel. Es ist aufgebaut wie eine Web-Anwendung mit Backend und Frontend auf demselben Rechner: Ein Simulationskern in Rust enthält die gesamte Spiellogik und läuft in festen Simulationsschritten auf mehreren Kernen. Eine Präsentation in TypeScript (Electron, React, PixiJS) zeigt den Zustand an und nimmt Befehle des Spielers entgegen. Prägende Kernentscheidung ist die strikte Trennung: Der Kern kennt keine Darstellung, und Spiellogik liegt nie in der Präsentation. Das sichert Testbarkeit ohne Grafik, Leistung und Austauschbarkeit der Darstellung (etwa für eine spätere isometrische Ansicht oder einen Wechsel der Präsentationstechnik, siehe ADR-002).

**Architektur-Pattern:** Simulationskern mit austauschbarer Präsentationsschicht (Kern/Hülle-Trennung, datengetriebene Inhalte) `[BELASTBAR]` seit 2026-10-13 – siehe ADR-003; validiert durch Spikes 1.1–1.5 (ADR-014).

**Kommunikations-Grundmodus:** Präsentation → Kern: Befehlsnachrichten. Kern → Präsentation: Zustandspuffer im Kern-Prozess, je Bild als Kopie per `MessagePort` an den Renderer übertragen (ADR-009), plus Ereignisstrom. Präsentation ↔ Plattform: typisierte Electron-Preload-Schnittstelle (S-6). Plattform ↔ Kern-Prozess: Nachrichten des Utility-Prozesses (S-8, ADR-032). `[BELASTBAR]` seit 2026-10-15 – umgesetzt in 2.7, gemessen auf Mac und Referenz-PC.

**Plattformen:** Windows, Linux, macOS (nur Apple-Chips, ADR-012) `[BELASTBAR]` – harte Randbedingung aus der Vision.

**Auslieferungseinheit:** eine Desktop-Anwendung je Plattform, keine Server, keine Online-Dienste `[BELASTBAR]` – harte Randbedingung aus der Vision.

<!-- ANCHOR:modul-karte -->
## 2. Modul-Karte

Durchgezogene Linie = `[VORLÄUFIG]` festgelegt, gestrichelt = `[OFFEN]`. Nur diese Beziehungen sind erlaubt.

```mermaid
graph TB
  subgraph Electron-Hauptprozess
    PLAT[Plattform<br/>Fenster, Dateien, Spielstände, Logs, Start des Kern-Prozesses]
  end
  subgraph Präsentation – TypeScript, Renderer
    UI[Oberfläche<br/>React, Panels, Werkzeuge]
    FELD[Spielfeld<br/>PixiJS, Kamera, Overlays]
    AUD[Audio]
    LOC[Lokalisierung]
    BENCHTS[Benchmark & Leistung<br/>Leistungsanzeige, Messwerkzeug]
  end
  subgraph Brücke
    BEF[Befehlskanal S-2]
    ZUS[Zustandspuffer S-1]
    EVT[Ereignisstrom S-3]
    QRY[Abfrage S-7]
  end
  subgraph Simulationskern – Rust, napi-rs im Electron-Utility-Prozess
    TAKT[Takt & Weltzustand]
    WELT[Welt & Bau]
    WEG[Wegfindung & Passagierführung]
    VERK[Verkehr & Verkehrssteuerung]
    FLUG[Flugbetrieb]
    ABFG[Abfertigung & Gepäck]
    PERS[Personen]
    WIRT[Wirtschaft & Management]
    EREIG[Ereignisse]
    BENCH[Benchmark & Leistung]
  end
  INH[Inhalte & Mods<br/>Datenpakete, Lader im Kern-Prozess]

  UI -->|Befehle| BEF
  FELD -->|Befehle| BEF
  BENCHTS -->|Debug-Befehle| BEF
  BEF --> TAKT
  TAKT --> ZUS
  TAKT --> EVT
  ZUS --> FELD
  ZUS --> UI
  ZUS --> BENCHTS
  EVT --> UI
  EVT --> FELD
  EVT --> AUD
  EVT -->|Ereignisse, coreStats| BENCHTS
  UI -->|Tabellen, Details, Katalog| QRY
  BENCHTS -->|Test-Tabelle| QRY
  QRY --> TAKT
  LOC --> UI
  INH -->|Sprachpakete lang/, geprüft im Kern-Prozess, über Plattform lang.*, ADR-031| LOC
  INH -->|Atlanten aus dem Build, Bildname = Objekt-ID, ADR-032| FELD
  UI -->|Preload-API S-6| PLAT
  LOC -->|lang.*, settings.* S-6| PLAT
  BENCHTS -->|measure.* S-6| PLAT
  PLAT <-->|S-8: Start, Port, Spielstände, Pakete, Sprachen, Autosave| TAKT
  PLAT -->|S-8: Pakete wählen, Texte holen| INH
  INH --> TAKT
  TAKT --- WELT & WEG & VERK & FLUG & ABFG & PERS & WIRT & EREIG & BENCH
  INH -.->|Code-Mods OFFEN| UI
```

Kennungen der Knoten sind eindeutig (ADR-032, K-1: zuvor standen Abfrage und Abfertigung & Gepäck unter derselben Kennung). Die Kern-Module untereinander kommunizieren ausschließlich über öffentliche Lese-Methoden des Weltzustands und interne Ereignisse des Takts, nicht durch direkten Zugriff auf interne Strukturen anderer Module (ADR-039). Feste Reihenfolge der Fachmodule im Takt, beim Laden, in der Zustands-Prüfsumme und im Spielstand: Welt & Bau → Wegfindung → Personen; ein Modul liest nur Module vor ihm und ändert nur seinen eigenen Zustand. Wirkungen legt ein Modul als internes Ereignis mit seiner Stufe ab (`core/src/internal.rs`): Stufen nach dem Erzeuger erhalten es im selben Schritt, Stufen an oder vor ihm im nächsten. Die Stelle von Verkehr legt 3.4 fest, Abfertigung & Gepäck 3.5, Flugbetrieb und Wirtschaft & Management 3.6, Ereignisse 5.6 (Regel: Erzeuger vor Verbraucher). Die Datenhaltung ist entschieden (ADR-010): eigene Felder je Objektart, kein ECS-Paket.

<!-- ANCHOR:module -->
## 3. Module (detailliert)

### Modul: Takt & Weltzustand [BELASTBAR]

- **Reifegrad:** `[BELASTBAR]`, seit 2026-10-13, durch Umsetzung in Schritt 2.2 (Regel-007): Takt, Zeitsteuerung, S-2, S-3 und Prüfmodus mit Tests, Kern-Benchmark als CI-Gate (ADR-022); Weltzustand mit Raster und Wegweisern bestätigt 2.3; Struktur der Fachmodule fortgeschrieben durch ADR-039 (Umbau 3.9, Zustands-Prüfsumme wertgleich)
- **Verantwortung:** Führt die Simulation in festen Simulationsschritten aus, unabhängig von der Bildrate; nimmt Befehle aus dem Befehlskanal entgegen, verteilt Arbeit auf die Kern-Module und auf mehrere Threads, schreibt den sichtbaren Zustand in den Zustandspuffer.
- **Nicht-Verantwortung:** keine Darstellung, keine Dateizugriffe, keine Spielregeln einzelner Fachbereiche.
- **Öffentliche Schnittstellen:** S-1, S-2, S-3, S-5
- **Interne Struktur:** Je Objektart getrennte Felder „heiß" (je Tick gebraucht) und „kalt" (nur bei Ereignissen) in eigenem Rust-Code, kein ECS-Paket; Tick in zwei Phasen (Bewegung liest Zustand des Vortick, danach vertauschbare Zählungen), parallel mit rayon; bitgleich über Threadzahlen (ADR-010, `[BELASTBAR]` seit ADR-014).
- **Abhängigkeiten (andere Module):** ruft die Stufen der Fachmodule je Schritt in fester Reihenfolge auf und verteilt die internen Ereignisse (ADR-039)
- **Abhängigkeiten (extern):** `rayon`, `serde`; `ts-rs` nur hinter dem Feature `ts` (Typen-Export, ADR-021)
- **Technologie:** Rust
- **NFRs:** Rechenzeit pro Simulationsschritt muss bei höchster Spielgeschwindigkeit im Referenzszenario in das Zeitbudget passen (Abschnitt 6)
- **Betriebsart:** natives Node-Modul (napi-rs) in einem Electron-Utility-Prozess, Simulation auf eigenen Rust-Threads (ADR-009, `[BELASTBAR]` seit ADR-014); Kern-Crates ohne Anbindungscode (Regel-006).
- **Determinismus:** bitgleich, solange neue Wegweiser zu festem Tick übernommen werden (Prüfmodus für Tests); im normalen Spiel werden sie übernommen, sobald fertig, Spiellogik darf davon nicht abhängen (ADR-010).
- **Zeitmodell (ADR-020):** feste Tick-Länge von 1/3 Spielsekunde; 1× = 60, 2× = 120, 3× = 180 Ticks je Sekunde (Spieltag 72 bzw. 24 Minuten); Geschwindigkeiten als Spielwerte in Zellen je Spielsekunde aus Datenpaketen.
- **Umsetzung (Schritt 2.2, `core/src/`):** `time` (Zeitmodell, Kalender: Tick 0 = Tag 1 des Jahres 1, 00:00; Uhrzeit des Spielbeginns über `start_tick` der Sitzung), `command` (S-2 mit Strukturprüfung), `event` (S-3 mit `seq` je Sitzung, Flusssteuerung und Überlauf), `simulation` (Sitzungen, Kern-Zustände, Befehlsverarbeitung, Takt), `adoption` (Übernahme von Hintergrund-Ergebnissen: sobald fertig oder im Prüfmodus zu festem Tick), `pacer` (Echtzeit-Takt und Rückstandsmeldung), `runner` (Takt auf eigenem Thread), `world` (Personen mit heißen Feldern in zwei Phasen; Bewegung bis 2.3 synthetisch), `hash` (deterministische Zustands-Prüfsumme). Seit Stufe 2.5a speichert und lädt `savegame` den Weltzustand nach S-5; eine `FieldSet` behält dafür ihre Eingabe (Schnappschuss des Rasters und Ziele). Seit Schritt 2.3 hält `world` den vollständigen Weltzustand (Raster, Ziele, Wegenetze, Wegweiser, Personen; siehe Module Welt & Bau und Wegfindung), die Übernahme neuer Wegweiser läuft über `adoption`, die Neuberechnung auf einem eigenen Hintergrund-Pool (`background_threads`), damit lange Berechnungen den Takt nicht verzögern; die alten Wegweiser werden im Hintergrund freigegeben. Der Echtzeit-Takt rechnet aufgelaufene Ticks in Arbeitsscheiben von höchstens 16 ms ab; der Rückstand ist auf eine Sekunde Echtzeit begrenzt, darüber verfällt Zeit (das Spiel läuft dann langsamer, statt Arbeit aufzustauen).
- **Struktur der Fachmodule (Schritt 3.9, ADR-039):** Je Fachmodul ein Ordner in `core/src` mit Zustand, Spielstand-Teil, Prüfung beim Laden und Beitrag zur Zustands-Prüfsumme an einer Stelle: `build/` (Welt & Bau), `wayfinding/` (Wegfindung), `persons/` (Personen). `world` setzt sie in der festen Reihenfolge zusammen; `World::step` ruft je Schritt die Stufen auf. Seit 3.2 (fortgeschrieben durch ADR-054) liegen Terminalstationen mit Eintrittsziel, Queuekette, Bedien-/Abgangszelle, Kapazität und Bedienzeit in Welt & Bau; Personen halten räumliche Phasen, Eintrittstickets, Reservierungen und Bedienreste sowie Gruppe, Reisezustand und Wartezeit und folgen Check-in → Security → Gate bzw. Gate → Exit. S-7 erhält nur aggregierte Stationswerte aus dem Bild-Schnappschuss. Spielstand-Format 2 (S-5), seit 3.1a Format 3, seit 3.1c Format 4, seit 3.2 Format 6 (ADR-054, zuvor Format 5).

### Modul: Welt & Bau [BELASTBAR]

- **Reifegrad:** `[BELASTBAR]` (Grundraster), seit 2026-10-14, durch Umsetzung in Schritt 2.3 (Regel-007): Raster in Blöcken, Zonen, Wegenetze als Datenstrukturen, Ziele mit Ladungsart; Tests gegen eine dichte Referenz, Benchmark als CI-Gate (ADR-023). Bauen, Bodenbelag und Wandart, Einzelobjekte und Abriss mit Wirkung seit 3.1a (ADR-042; Sofortwirkung), Bauaufträge mit Bauarbeitern in 3.1c, Verkehrslogik der Wegenetze in 3.4
- **Verantwortung:** Rechtwinkliges Raster mit fünf Etagen (2 m je Zelle, ADR-020) für Gebäude, Straßen, Vorfeld, Rollwege und Bahnen, Fundamente, Wände, Objekte, Zonen, Räume, Terminalbereiche; Bauplanung, Bauaufträge, simulierter Bau durch Bauarbeiter, Abriss und Versetzen; meldet Änderungen an Wegfindung und Verkehr.
- **Nicht-Verantwortung:** keine Wegberechnung, keine Darstellung der Bauvorschau (das macht das Spielfeld anhand des Zustands).
- **Öffentliche Schnittstellen:** Bau-Befehle über S-2
- **Interne Struktur:** Raster je Etage in Blöcken von 32 × 32 Zellen; das Erdgeschoss ist voll belegt, die übrigen Etagen nur dort, wo gebaut ist (ADR-020). Aus den Bauten abgeleitete Wegenetze (Fahrspuren, Rollweg-Knoten, Bahnen) liegen im Weltzustand und werden vom Verkehr genutzt. Änderungen werden an abhängige Module gemeldet. Jede Zelle trägt eine Flächenart (öffentliche Gehfläche, Vorfeld-Gehweg, Querung, Stellplatzfläche, Vorfeld und Rollweg, Bahn, Straße, Gelände) und das Merkmal Personalzone in freien Bits des Flag-Bytes; jedes Ziel trägt ein Zugangsprofil (ADR-037). Umsetzung seit 3.1a: `build/grid.rs` (`AreaKind`, `STAFF_ZONE`, Prüfung unbenutzter Flag-Bits beim Setzen und Laden) und `build/access.rs` (`AccessProfile` mit fester Tabelle Profil × Flächenart, Personalzone nur verlassen, Zonenregel außer für Sicherheit und Bauarbeiter); das Zuweisen der Profile an Ziele (Schalter, Kontrolle, Gate) folgt in 3.2.
- **Bauen mit Wirkung (Schritt 3.1a, ADR-042, `core/src/build/objects.rs`):** Böden und Wände sind Werte der Zelle (zwei `u16` je Zelle: Bodenbelag und Wandart, jeweils die Nummer des Typs in der **Typtabelle** des Moduls plus 1, 0 für keine); Einzelobjekte (Möbel) sind Datensätze in einem `Pool` (Handle = Seriennummer, aufsteigend vergeben und nie wiederverwendet, Datensätze in Handle-Reihenfolge, Suche per Halbierung, ein veraltetes Handle findet nichts) und belegen Zellen; ein Belegungsverzeichnis je 32 × 32-Block (abgeleitet, nicht gespeichert) beantwortet Prüfung und Abriss ohne Suche über alle Objekte. Die Typtabelle (volle IDs, eine Nummer beim ersten Bauen) steht im Spielstand und macht die Zellen unabhängig von der Reihenfolge des Katalogs; S-1 rechnet sie in 3.1b über eine Umsetzungstabelle auf den Katalog-Index um. Ein sperrendes Objekt setzt `WALL` ohne Wandart auf seinen Zellen (Wegweiser, Personen und Zugangsregeln bleiben unverändert); ein Befehl prüft zuerst alles und ändert bei Ablehnung nichts (`blocked`, `needsFloor`, `floorLocked`, `outOfMap`, `limitExceeded`). `at` ist die Zelle mit den kleinsten Koordinaten des Fußabdrucks; Drehung 1 und 3 tauschen Breite und Tiefe. Der Objektzustand für S-1 ist seit 3.1c 0 gebaut, 1 geplant, 2 im Bau (ADR-045).
- **Bauaufträge und Anlieferstellen (Schritt 3.1c, ADR-045, `core/src/build/orders.rs`):** `build` und `buildArea` legen einen Auftrag an (Objektart `Order` im `Pool`, höchstens 65.536; Handle, Typ, Art – Boden mit Flächenart und Kostenfaktor, Wand oder Einzelobjekt mit Drehung und `blocks` –, Fußabdruck, Arbeitsmenge und geleistete Arbeit in Ticks eines Bauarbeiters). Ein offener Auftrag belegt seine Zellen (eigenes Belegungsverzeichnis je Block) und wirkt nicht auf Begehbarkeit und Wegweiser. Die Stufe „Welt & Bau“ nimmt die Arbeit der Bauarbeiter aus dem internen Ereignis „Arbeit geleistet“ (vom vorigen Schritt) und lässt fertige Aufträge in Handle-Reihenfolge wie einen Bau aus 3.1a wirken. Anlieferstellen (Objektart `DeliveryPoint`, höchstens 16) sind Einzelobjekte mit der Zahl ihrer Bauarbeiter; sie stehen sofort, auch auf Gelände, und sperren nie. `demolish` storniert berührte Aufträge und hinterlässt im Erdgeschoss Gelände. Interne Ereignisse „Baustellen geändert“, „Anlieferstelle gebaut“, „Anlieferstelle abgerissen“. Ein neues Spiel hat im Erdgeschoss Gelände (`Cell::TERRAIN`), das nur Bauarbeiter betreten; Szenarien bauen weiter direkt (`complete_orders` lässt offene Aufträge sofort wirken, für Tests). Für S-1 liefert das Modul je Zelle unter einem Auftrag den Zustand und den geplanten Typ (`planned_cell`).
- **Abhängigkeiten:** Inhalte (Objektdefinitionen), Wirtschaft (Kosten)
- **NFRs:** Bauaktion im nächsten Bild sichtbar; Neuberechnungen inkrementell und im Hintergrund
- **Umsetzung (Schritt 2.3, seit 3.9 in `core/src/build/`, ADR-039):** Zustand `Build` mit Raster, Zielen und Wegenetzen, Spielstand-Teil und Prüfung beim Laden; `set_walls` legt das interne Ereignis „Raster geändert“ ab. `grid` (Raster in 32 × 32-Blöcken je Etage −2 … +2; Erdgeschoss mit allen Blöcken, übrige Etagen nur bei Bedarf; nicht gespeicherte Zellen sind Leere und nicht begehbar; Zelle = Flags `WALL`/`STAIRS`, Zone, Kostenfaktor 1 … 40 in Zehnteln; Blöcke teilen sich per `Arc`, ein Schnappschuss für die Hintergrundberechnung kostet einen Zeiger je Block; Änderung wird mit Fehlercode abgelehnt, nicht still korrigiert), `network` (Wegenetze für Straßen, Rollwege und Bahnen als gerichtete Graphen auf Rasterzellen, ohne Verkehrslogik: Fahrspur-Eigenschaften, Vorrang und Reservierung folgen in 3.4), `target` (Ziele als Startzellen der Wegweiser, höchstens 255; Ladungsart `Passengers`/`Freight`, Fracht ohne Spielmechanik, FR-046), `scenario` (prozedurales Referenz-Terminal 768² × 5 für Benchmark und Tests, ersetzt durch das Referenzszenario aus Datenpaketen in 4.1). Zonen: Landseite → Sicherheit → Luftseite → Ausgang → Landseite als Einbahnregeln (aus Spike 1.2). Heiße Felder der Personen liegen in `world`; kalte Felder entstehen mit den Objektarten, die sie brauchen (Personen: 3.2).
- **Offene Fragen:** Granularität der Änderungsbereiche – geklärt in ADR-010: Wegweiser werden nach Bauänderungen vollständig im Hintergrund neu berechnet; feinere Änderungsbereiche nur, wenn eine Messung es verlangt. Zellgröße in Metern und Lage der Luftseite – geklärt in ADR-020 (2 m, Luftseite im selben Raster)

### Modul: Wegfindung & Passagierführung [VORLÄUFIG]

- **Reifegrad:** `[VORLÄUFIG]`, seit 2026-10-13, Begründung: Modul noch nicht umgesetzt; das Wegweiser-Prinzip selbst ist seit 2026-10-13 `[BELASTBAR]` (ADR-014)
- **Verantwortung:** Berechnet je Ziel Wegweiser für die ganze Karte (alle Etagen, unter Beachtung von Zonen und Kontrollen); bewertet Kacheln anhand von Bodenmarkierungen und Beschilderung; liefert Grundorientierung ohne Beschilderung (längere Wege, Suchverhalten); erkennt Unerreichbarkeit und deren Ursache für die Erklärung an den Spieler.
- **Nicht-Verantwortung:** kein Fahrzeug- und Rollverkehr (eigenes Modul); keine Entscheidung, welches Ziel eine Person wählt (Modul Personen).
- **Interne Struktur:** Ein Wegweiser je Ziel bzw. Zielgruppe, 1 Byte je Zelle, gespeichert nur in 32 × 32-Blöcken mit begehbaren Zellen (ADR-020), berechnet mit den Regeln des Zugangsprofils des Ziels (ADR-037: Fluggäste und Besucher, Personal, Sicherheitsbeamte, Vorfeldpersonal, Bauarbeiter; Personalzone für Fluggäste nur zum Verlassen; landseitige Ziele ohne Weg über die Kontrolle); ein Feldsatz für alle Profile außer Bauarbeitern, ein eigener Satz über dem Erdgeschoss für Bauarbeiter (je Anlieferstelle ein Feld, ein Feld zu allen Baustellen); keine Einzelweg-Suche je Fahrt (Messung 3.7), Dijkstra rückwärts vom Ziel mit Zonenregeln (Land → Kontrolle → Luft, Luft → Ausgang → Land) und Kostenfaktoren aus Bodenmarkierungen; Neuberechnung nach Bauänderungen vollständig im Hintergrund auf allen Kernen, Übernahme sobald fertig (ADR-010); Unerreichbarkeit mit Ursache (Zonenregel oder eingeschlossen). Feinwege für die letzten Meter zu Einzelzielen (z. B. Sitzplatz) offen.
- **Gemessen (Spike 1.2, 4 vCPU):** 512 × 512 × 2 Zellen, 29 Ziele: 14,5 MB, Neuberechnung 0,2–0,4 s; Aufwand linear in Zellen × Ziele.
- **Abhängigkeiten:** Welt & Bau (Raster, Zonen), Personen (Nachfrage nach Zielen)
- **NFRs:** Aufwand abhängig von der Zahl der Ziele, nicht der Personen; 10.000 Personen im Referenzszenario
- **Gemessen (Spike 1.5, 4 vCPU):** fünf Etagen, 768 × 768 (Terminal, ADR-013): 101 MB / 0,98 s mit 36 Zielen, 180 MB / 1,7 s mit 64; Speicherspitze während der Neuberechnung etwa doppelt.
- **Gemessen (Messung 2.8, 4 vCPU):** Terminal in Welten bis 3072² eingebettet: dicht 720 MB / 2,3 s (2048²) bis 1.620 MB / 5,2 s (3072²); in Blöcken 25,5 MB / 0,4 s (Terminal 512², 36 Ziele) bzw. 98 MB / 1,6 s (768², 64 Ziele) unabhängig von der Weltgröße (Rechenzeit ersatzweise gemessen, ADR-020).
- **Gemessen (Spike 1.5, Referenz-PC und Mac M3 Pro):** volle Neuberechnung 768 × 768 × 5 mit 36 Zielen im Hintergrund 0,29 s (22 Threads), 0,66 s (6 Threads), 0,60 s (Mac, 9 Threads); Prinzip `[BELASTBAR]` seit 2026-10-13 (ADR-014).
- **Umsetzung (Schritt 2.3, seit 3.9 `core/src/wayfinding/flowfield.rs`; Zustand `Wayfinding` in `core/src/wayfinding/mod.rs` mit aktiven Wegweisern, Übernahme der Neuberechnung und Spielstand-Teil, ADR-039):** Rückwärts-Dijkstra mit Bucket-Queue (ganzzahlige Kosten: gerade 10, diagonal 14, mal Kostenfaktor der verlassenen Zelle, Treppe 40; keine Abkürzung über Ecken; Zonenregeln) je Ziel, gespeichert als ein Byte je Zelle (Richtung 0 … 9, `ARRIVED`, `UNREACHABLE`) nur in Blöcken mit begehbaren Zellen. Eine `FieldSet` entsteht vollständig aus einem Schnappschuss des Rasters, ist danach unveränderlich und wird als Ganzes übernommen (ADR-010); die Felder werden parallel berechnet, jedes sequenziell, das Ergebnis ist unabhängig von der Threadzahl. Die Anzeige konkreter Sperrursachen gehört zu 3.3 (FR-043). Die inkrementelle Reparatur aus dem Spike entfällt (ADR-010: volle Neuberechnung).
- **Umsetzung (Schritt 3.1a, ADR-041, ADR-037):** Beim Dauerbau läuft höchstens eine Neuberechnung; weitere Änderungen des Rasters (auch mehrere in einem Schritt) merkt `Wayfinding` als eine Folgeanfrage („Änderung liegt vor, noch nicht angefragt“, `dirty`), die mit der Übernahme des laufenden Ergebnisses startet. Der Zustand steht im Spielstand (Format 3) und in der Prüfsumme (FR-004). Jedes Ziel wird mit den Regeln seines Zugangsprofils berechnet (`build/access.rs`, `flowfield.rs`: `dijkstra(…, rules, …)`); die Schrittprüfung der Personen (`FieldSet::step_target`) nimmt das Profil ihres Ziels. Zähler der Hintergrundarbeit (`wayfinding/gauge.rs`: Neuberechnungen, Feldsätze, Schnappschuss-Kopien mit Spitzen) dienen nur der Messung. Der Auftrag, überholte Anfragen nicht weiterzurechnen, ist damit durch Nicht-Starten erfüllt; `Adoption` selbst ersetzt bei einer ausdrücklichen Anfrage (`Simulation::request_recompute`) weiter eine offene.
- **Satz der Bauarbeiter (Schritt 3.1c, ADR-045, `core/src/wayfinding/mod.rs`):** Jede Neuberechnung rechnet aus demselben Schnappschuss zwei Sätze nebeneinander (`Fields::compute`, `rayon::join`): den Hauptsatz und den Satz der Bauarbeiter über dem Erdgeschoss (`ground_only`) mit dem Feld `SITES` zu allen Baustellen (Startzellen: für Bauarbeiter begehbare Nachbarzellen der offenen Aufträge außerhalb jedes Fußabdrucks) und einem Feld je Anlieferstelle. Ohne Anlieferstelle hat der Satz kein Feld und kostet nichts. Jeder Satz hat seine eigene Topologie (Blöcke mit einer für seine Profile begehbaren Zelle, `9b36e7d`), so zieht Gelände die Felder der Fluggäste nicht über die Karte. Anlass einer Neuberechnung: Raster, Baustellen oder Anlieferstellen geändert; beide Sätze zählen im Dauerbau-Gate als ein Feldsatz (ADR-041).
- **Schrittregeln (3.3):** `build/access.rs` bündelt Zonenzugang, die Begehbarkeit der beiden Eckzellen bei Diagonalen und die Treppenprüfung an beiden Enden. Der Wegweiser nutzt die Regeln mit Nachbarzellen aus dem Schnappschuss. Die Passagierbewegung prüft den konkreten Schritt mit den Zellen des aktuellen Rasters.
- **Personalzonen-Diagnose (3.3):** Beim Feldaufbau werden von bereits erreichbaren Personalzellen aus zusätzliche erreichbare Zellen ermittelt, wenn allein der Personalzonen-Zugang gelockert wird. Für betroffene Ziele dient ein Bit je Zelle als Nachweis. Das Stationspanel erhält den Grund in S-7, wenn Ziel und Rasterstand zum Feld passen. Das Bitfeld wird aus dem gespeicherten Schnappschuss neu berechnet.
- **Zonenregel-Diagnose (3.3):** Beim Feldaufbau werden zusätzlich die Zellen ermittelt, die bei unverändertem Personalzugang und unveränderter Geometrie allein ohne die gerichtete Land-/Luftseitenregel erreichbar wären. Das Bitfeld wird wie die Personalzonen-Diagnose aus dem Schnappschuss abgeleitet und nur bei passendem Raster und Ziel angezeigt.
- **Fußweg-Diagnose (3.3):** Wenn Anreisebereiche unerreichbar sind, erhält der Feldsatz eine gemeinsame Tabelle verbundener Fluggast-Fußwege. Sie beachtet Begehbarkeit und Treppen, aber keinen Zonenzugang. Die Tabelle entsteht im Hintergrund aus demselben Schnappschuss wie die Wegweiser; das Stationspanel erhält den Grund über S-7 nur bei gültigem Eintritt und passendem Rasterstand. Kein eigener Feldsatz und keine Suche je Person.
- **Gemessen (Schritt 3.1a, 4 vCPU, `core/benches/continuous_build.rs`):** Wanderwand im Referenz-Terminal, eine Bauaktion alle 0,25 s über 30 s. Vor der Korrektur: 0 Übernahmen in 210 s, bis zu 110 Neuberechnungen und 111 Schnappschuss-Kopien gleichzeitig, 8 Feldsätze, 810 MB Prozessspeicher (Ableitung aus ADR-036 bestätigt). Danach: 13 Übernahmen während des Bauens, längster Abstand 2,4 s, letzter Stand nach 3,6 s übernommen, höchstens 1 Neuberechnung, 3 Feldsätze und 2 Schnappschuss-Kopien gleichzeitig, 223 MB Prozessspeicher, Schritt p99 1,1 ms. Die Profil-Regeln kosten in der Neuberechnung rund 18 % (Container, abwechselnd gemessen: 1234 ms vor, 1462 ms nach `d86e3c1`; GitHub-Runner Lauf 40219644818: 3219 ms, Grenze 4000 ms). Dauerbau auf dem Runner (gleicher Lauf): 8 Übernahmen beim Bauen, längster Abstand 3,6 s, letzter Stand nach 5,3 s, Spitzen 1 / 3 / 2, 223 MB.
- **Gemessen (Schritt 2.3, 4 vCPU, `core/benches/flowfield.rs`):** Terminal 768² × 5 in Welt 2048², 64 Ziele: 1,5 Mio. Zellen in Blöcken, 101 MB, volle Neuberechnung 1,13–1,23 s auf allen vier Kernen (vor der Optimierung der Nachbarzugriffe 1,65 s; GitHub-Runner 2,48 s, Lauf 38486734288 ff.); Schritt mit 10.000 Personen im Echtzeit-Takt 3× während zwei Neuberechnungen im Hintergrund: Mittel 0,3 ms, p99 0,9 ms, Übernahme-Schritt unter 1 ms (mit 2 Simulations- und 2 Hintergrund-Threads; mit mehr Threads als Kernen schwankt p99 zwischen 2 und 4 ms).
- **Gemessen (Schritt 3.7, 4 vCPU, `spikes/3.7-personengruppen/`):** Referenz-Terminal mit Vorplatz, 6 Walk-out-Gehwegen und 17 Stellplatzflächen in Welt 2048²: 1,65 statt 1,50 Mio. Zellen; ein Satz für Fluggäste und Personal mit 79 Zielen 130 MB, 2,6 s; Bauarbeiter 5,1 MB je Feld, zwei Felder 10 MB, 0,6 s; ein Satz für alle Gruppen 444 MB, 9–11 s; A* je Fahrt im Terminal Median 18–61 ms, p99 170–272 ms.
- **Offene Fragen:** Modell für „Suchen ohne Schilder" und Feinwege – Erkundung 3.11 vor 3.3 (ADR-036); Aufgabenfelder für wechselnde Einzelziele des Personals `[VORLÄUFIG]` – Entscheidung in 5.6 (ADR-037)

### Modul: Verkehr & Verkehrssteuerung [VORLÄUFIG]

- **Reifegrad:** `[VORLÄUFIG]`, seit 2026-10-13
- **Verantwortung:** Straßenverkehr (Fahrspuren je Richtung, Vorfahrt automatisch oder je Kreuzung manuell, kein Einfahren in blockierte Kreuzungen), Rollverkehr auf vom Spieler gezogenen Rollweg-Knoten, Vorrang-Rangfolge (ADR-005), automatische Verkehrssteuerung in der Rolle von Tower und Rollkontrolle (Rollrouten, Abflugreihenfolge, Startfreigabe am Gate, „Aufrollen und Warten", Eingriff bei drohender Blockade).
- **Nicht-Verantwortung:** keine Fußgänger (Wegfindung); keine Abfertigungslogik am Stellplatz (Abfertigung).
- **Interne Struktur:** Wegenetze im Weltzustand für Straßen (Fahrspuren), Rollwege (Rollweg-Knoten) und Bahnen, abgeleitet aus den Bauten im Raster (ADR-020); Reservierung von Abschnitten; Konfliktlösung nach Rangfolge; Querungen mit dem Raster der Personen (Zebrastreifen, Vorfeld-Gehwege): Der Verkehr führt je Querung einen Zustand, Personen und Fahrzeuge kommen im Wechsel dran, bei Rang 1 betritt niemand die Querung neu (ADR-037).
- **Abhängigkeiten:** Welt & Bau, Flugbetrieb, Abfertigung, Ereignisse (Einsatzfahrzeuge)
- **NFRs:** kein Stillstand, der sich nicht selbst auflöst; Wartegründe sind abfragbar
- **Offene Fragen:** Verfahren zur Blockadevermeidung – Erkundung 3.12 vor 3.4 (ADR-036)

### Modul: Flugbetrieb [VORLÄUFIG]

- **Reifegrad:** `[VORLÄUFIG]`, seit 2026-10-13
- **Verantwortung:** Airlines, Verträge, Flugangebote, Flugplanung (manuell und automatisch), Bahnen und Bahnbetrieb, Tower- und Radarlimits, Flugstatus, GA-Verkehr, Hubschrauber (DLC-Umfang), später Cargo.
- **Nicht-Verantwortung:** keine Bewegung der Flugzeuge am Boden (Verkehr); keine Services am Stellplatz (Abfertigung).
- **Abhängigkeiten:** Inhalte (Flugzeugtypen, Airlines), Verkehr, Abfertigung, Wirtschaft
- **Offene Fragen:** Datenmodell erweiterbar für Cargo (ADR-006) – Erkundung vor Umsetzung

### Modul: Abfertigung & Gepäck [VORLÄUFIG]

- **Reifegrad:** `[VORLÄUFIG]`, seit 2026-10-13
- **Verantwortung:** Check-in (inkl. Online-Check-in-Anteil, Self Bag Drop), Sicherheits- und Grenzkontrolle mit Technikstufen, Boarding, Turnaround-Services, Gepäckanlage mit dreistufiger Gepäckkontrolle, Versorgungsketten (Treibstoff, Catering, Enteisung, Reinigung).
- **Nicht-Verantwortung:** keine Fahrzeugbewegung (Verkehr), keine Personalverwaltung (Personen).
- **Abhängigkeiten:** Welt & Bau, Personen, Verkehr, Flugbetrieb, Wirtschaft
- **Offene Fragen:** Simulationsmodell der Gepäckbänder (Einzelstücke vs. Ströme) bei großen Mengen – Erkundung vor Umsetzung

### Modul: Personen [VORLÄUFIG]

- **Reifegrad:** `[VORLÄUFIG]`, seit 2026-10-13
- **Verantwortung:** Passagiere (Bedürfnisse, Zielwahl, Verhalten, Zufriedenheit), Personal (Typen, Können, Schichten, Pausen, Zufriedenheit, Gewerkschaft), Aufgabenverteilung.
- **Gruppen (ADR-037):** Fluggäste, Besucher, Personal und Franchise-Personal, Sicherheitsbeamte, Vorfeldpersonal (zu Fuß, wo verbunden, sonst per Servicewagen), Bauarbeiter; keine Crew, keine Einweiser. Jede Gruppe nutzt nur Ziele ihres Zugangsprofils; Personal nutzt für öffentliche Ziele die Wegweiser der Fluggäste.
- **Nicht-Verantwortung:** keine Wegberechnung (Wegfindung).
- **Umsetzung (Schritt 3.9, `core/src/persons/`, ADR-039):** Zustand `Persons` mit den heißen Feldern je Person (erste Objektart im `Pool`), Bewegung entlang der Wegweiser in zwei Phasen, Zielwahl (neutrale Debug-Personen mit Zufallsgenerator; seit 3.2 Abflug-/Ankunftsgruppen mit Stationsfolge und FIFO, Bedürfnisse/Geduld ausdrücklich in 5.4 nach ADR-051), Zählung je Etage, Spielstand-Teil und Prüfung beim Laden. Liest Welt & Bau (begehbare Zellen, Ziele, Stationskonfiguration) und Wegfindung (Wegweiser). Die Format-5-Invarianten aus ADR-051 sind im neuen Format durch ADR-054 fortgeschrieben; Nummern bleiben aus dem Bestand abgeleitet und bei drohendem Überlauf ordnungserhaltend verdichtet.
- **Terminalnachbesserung (3.2, ADR-054/055):** internes `persons/station.rs` besitzt gespeicherte räumliche Phasen, Eintrittstickets, Queue-/Kantenreservierungen und Bedienreste. `station_tests.rs` prüft tatsächliche Übergänge, Vorstau-FIFO und Fortsetzung. Welt & Bau besitzt die disjunkte Geometrie; bestehende Wegweiser führen zum Eintritt. Service beginnt am realen Bedienpunkt, Complete bleibt eingefroren. Abgeleitete Listen/Belegung werden nach Laden/Leeren rekonstruiert; S-7 aggregiert Backlog/Queue/Bedienung/Abgang/Abschluss einmal über den Bestand. Format 6/Port 3; [Verträge](architecture-schnittstellen.md), [Nachweismatrix](research/3.2-nachbesserung-nachweise.md). Keine neue Modulbeziehung. C3/Lektion und C5 einschließlich aktueller Diagonalecken/Treppen lokal nachgewiesen; Linux-E2E mit SwiftShader und beide Pixelmasken auf dem Merge-Stand bestätigt. Der geprüfte Passagier-Minimalfluss ist seit 2026-11-30 BELASTBAR. Das Modul insgesamt bleibt VORLÄUFIG, Geduld folgt in 5.4.
- **Bodenmarkierungen (3.3, ADR-059):** Welt & Bau speichert bevorzugte und zu meidende Wege getrennt von Bodentyp und Bodenkosten. Flächige Bauaufträge setzen oder entfernen sie nach der Arbeit; die Wegfindung verwendet die effektiven Kosten, ohne den Bodenwert zu überschreiben. S-1 zeigt auch offene Markierungsaufträge; S-4 ergänzt den Effekt, S-5 verwendet Format 7 und lehnt Format 6 vor 1.0 ab. Die Prüfung von 3.3 ist noch nicht abgeschlossen.
- **Stromdaten (3.3, ADR-060):** Personen behalten ihre Startzelle; für aus Format 7 migrierte Personen ist sie unbekannt. Der S-7-Snapshot aggregiert nach angefragter Fläche, Etage, Herkunft und aktuellem Ziel; pro Antwort höchstens 4.096 Felder mit Dichte, unbekannter Herkunft und Wartezeit. Format 8 speichert die Herkunft und migriert Format 7. Der visuelle Vergleich und die Abnahme sind noch offen.
- **Orientierung beim Stationsantritt (3.3):** Der Personenlauf nutzt den geteilten Wegweiser. Ein begrenzter Seitenweg auf unmarkiertem Boden muss unmittelbar zur nächsten Zelle des direkten Weges zurückführen. Beide Kanten müssen im aktuellen Raster zulässig sein. Der bestehende Bewegungszustand erhält den begonnenen Schritt bei Speichern und Laden.
- **Bauarbeiter (Schritt 3.1c, ADR-045, `core/src/persons/workers.rs`):** eigene Objektart `Worker` (Gruppe 9, höchstens 16 × 64) mit Lage, Richtung, Zustand (0 unterwegs mit Material, 1 arbeitet, 2 zurück), Anlieferstelle, Auftrag und Restarbeit der Ladung (15 Arbeitsminuten). Eine neue Anlieferstelle bringt ihre Bauarbeiter (auch in der Pause), eine abgerissene nimmt sie mit. Gang: Feld „alle Baustellen“ → an der Ankunftszelle der Auftrag mit dem kleinsten Handle, dessen Fußabdruck sie berührt → Arbeit je Tick bis die Ladung leer oder der Auftrag weg ist → Feld der Anlieferstelle → neue Ladung. Ohne Auftrag an der Ankunftszelle geht der Bauarbeiter mit der Ladung zurück, ohne Baustelle wartet er an der Anlieferstelle; steht er auf einer Zelle, die für ihn nicht mehr begehbar ist (fertige Wand über einem Vorbeigehenden), kommt er an seine Anlieferstelle zurück. Die Arbeit je Auftrag geht als internes Ereignis „Arbeit geleistet“ an Welt & Bau (nächster Schritt). Bauarbeiter bewegen sich seriell nach den übrigen Personen, zählen im Erdgeschoss mit und sperren den Nachtsprung nicht.
- **Abhängigkeiten:** Wegfindung, Welt & Bau, Abfertigung, Wirtschaft
- **NFRs:** Personen als kompakte Daten; keine sich ansammelnden Prozesse über die Spielzeit (Lehre aus dem Original)

### Modul: Wirtschaft & Management [VORLÄUFIG]

- **Reifegrad:** `[VORLÄUFIG]`, seit 2026-10-13
- **Verantwortung:** Einnahmen, Ausgaben, Gebühren, Kredite, Budget, Führungskräfte, Forschung und Programme, Bewertungen und Serviceziele, Auszeichnungen, Beschaffung.
- **Abhängigkeiten:** alle Fachmodule liefern Kennzahlen; Inhalte (Forschungsbaum, Preise)

### Modul: Ereignisse [VORLÄUFIG]

- **Reifegrad:** `[VORLÄUFIG]`, seit 2026-10-13
- **Verantwortung:** Notfälle, Wetter und Klima, Tiere, Störungen (Drohne, IT-Ausfall, Stromausfall), passive Ereignisse, Bewertung von Notfällen.
- **Abhängigkeiten:** Flugbetrieb, Verkehr, Abfertigung, Wirtschaft

### Modul: Benchmark & Leistung [VORLÄUFIG]

- **Reifegrad:** `[VORLÄUFIG]`, seit 2026-10-13
- **Verantwortung:** Integrierter Benchmark (wachsender Flughafen im Zeitraffer, Empfehlung zur Kartengröße), laufende Leistungsüberwachung und Warnungen, Leistungstest in der CI.
- **Teile:** Rust (Benchmarks unter `core/benches/`, Kennzahlen des Takts) und TypeScript im Renderer (Leistungsanzeige, Messwerkzeug `app/renderer/measure.ts`); der TypeScript-Teil nutzt S-1, S-2 (`debug`), S-3 mit `coreStats`, S-7 (Test-Tabelle) und S-6 `measure.*` (Modul-Karte seit ADR-032).
- **Abhängigkeiten:** Takt, Spielfeld (Bildrate), Inhalte (Benchmark-Szenario)
- **Leistungstest in der CI (seit Schritt 2.2, ADR-022; erweitert in 2.3, ADR-023):** `core/benches/flowfield.rs` misst die Neuberechnung der Wegweiser im Referenz-Terminal (rot über 4 s) und den Schritt während der Neuberechnung (rot bei p99 über 4 ms). `core/benches/tick.rs` misst 2.000 Simulationsschritte mit 10.000 Personen im Referenz-Terminal (4 Threads, Karte 2048²); Pflicht-Check „Kern-Benchmark" rot bei Mittelwert > 1 ms oder p99 > 4 ms; Trend nur als Anzeige in der Job-Zusammenfassung (`scripts/bench-report.mjs`). Seit 3.1a (ADR-041) misst `core/benches/continuous_build.rs` im selben Job den Dauerbau (Wanderwand, eine Bauaktion alle 0,25 s über 30 s): rot bei mehr als 8 s zwischen zwei Übernahmen neuer Wegweiser oder von der letzten Bauaktion bis zur Übernahme ihres Stands, bei mehr als 2 Neuberechnungen, 3 Feldsätzen oder 2 Schnappschuss-Kopien gleichzeitig; Prozessspeicher wird ausgegeben, nicht bewertet. Bei mehr als `OPENAIRSIDE_BENCH_ABORT_JOBS` Neuberechnungen gleichzeitig bricht der Lauf das Bauen ab (Schutz des Runners vor unkorrigiertem Code). Seit Q.6 schreiben alle drei Benchmarks das Prozessormodell (`cpuModel`, aus `core/benches/machine/`, ohne weitere Abhängigkeit; `unknown`, wo die Plattform es nicht nennt); die Zusammenfassung warnt, wenn es vom letzten Lauf auf `main` abweicht, weil die Änderung dann nicht vergleichbar ist.
- **Messwerkzeug (Schritt 2.7):** Konsolenbefehl `measure [Minuten]` (`app/renderer/measure.ts`): Langzeitlauf wie Spike 1.5 auf Produktionscode – Referenz-Terminal mit 10.000 Personen bei 3×, 10 s Aufwärmen, je 30-s-Fenster Bildrate und Bildzeiten, Rundlauf der Bildanforderung, lange Aufgaben des Renderers, Ticks/s, Schrittzeit und Rückstand (`coreStats`), Rückstandsmeldungen, Neuberechnung nach einer Bauaktion alle 10 s (`setWalls` im Erdgeschoss), Bauaktion bis zum Bild, Tabellenabfrage mit 1.000 Zeilen 4-mal je Sekunde; die Kamera wechselt je Fenster zwischen Übersicht und Kreisen über der dichtesten Stelle des Erdgeschosses. Ergebnis als JSON-Datei über S-6 `measure.report`, mit Speicher aller Prozesse. Seit Schritt 2.10 legt die Reihe nach dem Laden eine Szene mit 20.000 Objekt-Sprites aus den Atlanten (jedes 100. mit Ersatzgrafik) und 64 Zonenflächen über das Erdgeschoss des Terminals (`measureScene`) und schreibt Szene und Atlas-Stufe je Fenster ins Ergebnis; Anleitung und Probelauf `docs/research/2.10-messung.md`. Seit Schritt 3.15 je Fenster auch die Zahl der Antworten (`answers`) und der späten Antworten (`rttLate`: Rundlauf länger als ein Bildtakt, gemessen als Bildabstand p50), als Näherung der Zählung „spät“ aus dem Spike 3.14 ohne Zeitstempel im Kern-Prozess.
- **Offene Fragen:** Messgrößen und Schwellen der Empfehlung – nach Phase 1

### Modul: Brücke [BELASTBAR]

- **Reifegrad:** `[BELASTBAR]`, seit 2026-10-15, Begründung: Umsetzung 2.7 (Regel-007) mit Tests und Rauchtest auf drei Plattformen; Messung 2.7 auf Mac M3 Pro und Referenz-PC am 2026-10-15, `docs/research/2.7-messung.md`; zuvor `[VORLÄUFIG]` seit 2026-10-13
- **Verantwortung:** Überträgt Befehle von der Präsentation in den Kern und den sichtbaren Zustand vom Kern in die Präsentation, ohne JSON-Serialisierung großer Datenmengen je Bild.
- **Nicht-Verantwortung:** keine Spiellogik, keine Darstellung.
- **Öffentliche Schnittstellen:** S-1, S-2, S-3, S-7 (Abfragen einschließlich Katalog und Stationsstatistik)
- **Technologie:** Rust (eigene Brücken-Crate mit napi-rs, Regel-006) und TypeScript; TypeScript-Typen werden aus Rust-Typen erzeugt
- **Übertragungsweg:** `MessagePort` zwischen Kern-Prozess und Renderer, Bild je Frame als Kopie (ADR-009)
- **Offene Fragen:** Übertragungsumfang – geklärt in Spike 1.3: kompaktes Vollbild mit Filter auf Etage und Kamera-Ausschnitt, keine Änderungslisten (97–99 % der Personen bewegen sich je Tick). Abfrage-Schnittstelle für Tabellen – geklärt in ADR-021 (S-7)
- **Umsetzung (Schritt 2.7, Stand 2026-10-14, Schritt noch offen):** Der Rust-Teil ohne Anbindungscode liegt im Kern-Crate, damit er ohne Electron testbar ist (Regel-006 bleibt gewahrt: kein napi im Kern, keine Spiellogik in der Brücken-Crate): `core/src/port.rs` (Nachrichten, Handshake, Sitzungsprüfung, Zähler verworfener Nachrichten), `core/src/host.rs` (ein Port mit dem Takt-Thread, Ereignisse mit dem Bild oder spätestens alle 250 ms), Dreifachpuffer in `core/src/runner.rs`. Die Brücken-Crate `bridge/` wandelt nur um (Klasse `Core`, napi `serde-json`, ADR-024). Auf der TypeScript-Seite: `app/src/main/core-host.ts` (Utility-Prozess), `app/renderer/core-client.ts` (Renderer). Handles in der Test-Tabelle tragen die Sitzung als Generation.

### Modul: Spielfeld [VORLÄUFIG]

- **Reifegrad:** `[VORLÄUFIG]`, seit 2026-10-13
- **Verantwortung:** Draufsicht-Darstellung mit PixiJS über WebGL2: Raster, Gebäude, Personen, Fahrzeuge, Flugzeuge, Etagenwechsel, Overlays (Zonen, Wege, Wartegründe, Heatmaps), Bauvorschau, Kamera mit Zoom und Verschieben, Detailstufen.
- **Nicht-Verantwortung:** keine Spielregeln; wertet nur den Zustand aus und schickt Befehle.
- **Abhängigkeiten:** Zustandspuffer (S-1), Ereignisstrom (S-3, Befehlsantworten für das vorläufige Zeichnen), Katalog der Sitzung (S-7, ab 3.1), Grafik-Atlanten aus der SVG-Pipeline (Bildname = volle Objekt-ID, ADR-032)
- **Weltdarstellung** (Raster, Böden, Wände, Objekte, Zonen) `[BELASTBAR]` seit 2026-10-20 (ADR-038): Blöcke im Bild (S-1 Layout 2), Datentextur je 512² Zellen mit Shader (Kachel bzw. Mittelfarbe unter 4 Bildpunkten je Zelle), Objekte als Sprites je Block mit Zuschnitt; vereinfachte Übersicht mit Einstellung „alle Einzelheiten“ (5.1). Umsetzung 3.1, Speicher dort nachgemessen
- **NFRs:** 60 Bilder pro Sekunde im Referenzszenario auf der Zielhardware
- **Umsetzung (Schritt 2.7, Stand 2026-10-14):** `app/renderer/playfield.ts` mit PixiJS 8.20.1, Personen als Partikel eines `ParticleContainer` (Mindestgröße 2 Pixel), Kamera mit Zoom und Verschieben (`camera.ts`), Etagenwechsel; `pixi.js/unsafe-eval` ersetzt den eval-basierten Partikel-Upload, die CSP bleibt ohne `unsafe-eval`. Ohne WebGL fällt PixiJS auf das Canvas-Zeichnen zurück; die Leistungsanzeige nennt dann „renderer canvas". Das Raster selbst wird noch nicht gezeichnet (3.1).
- **Umsetzung (Schritt 2.10, Stand 2026-10-19):** `app/renderer/atlas.ts` liest die Bildliste der Atlanten (im Bündel über `import.meta.glob`, ohne `fetch`; Seiten als Bilder unter `img-src 'self'`, CSP unverändert), wählt die Stufe (8, 16, 32 px je Zelle) nach Vergrößerung und Pixelverhältnis und findet ein Bild über die volle Objekt-ID, sonst die Ersatzgrafik `missing` (ADR-032, L-4). Ohne gebaute Atlanten zeichnet das Spielfeld neutrale Zellen. (Die Szene des Messwerkzeugs aus 2.10 ist seit 3.1b durch die echte Weltdarstellung ersetzt.) Der Rauchtest prüft das Laden der Atlanten auf drei Plattformen (`data-atlas`).
- **Umsetzung (Schritt 3.1b, ADR-038):** `world-reader.ts` liest die Blöcke des Welt-Abschnitts (S-1 Layout 2) mit Längenprüfung; `world-texels.ts` schreibt je Zelle ein Texel (R Platz des Bodenbelags, G Platz der Wandart, B Zone) in Datentexturen zu 512² Zellen, die Plätze vergibt eine `SlotTable` beim ersten Auftreten eines Typs (höchstens 253 Typen im Kachelblatt, darüber Ersatzkachel; Landeplatz 6.1); `tile-sheet.ts` zeichnet das Kachelblatt (16 × 16 Kacheln in der Auflösung der Atlas-Stufe, nach Katalog-ID aus dem Atlas) samt Mittelfarben; `world-view.ts` hält Datentexturen, Netze mit dem Shader (Kachel, unter 4 Bildpunkten je Zelle die Mittelfarbe, Zonentönung für Zone 1 bis 3) und die Objekte als Sprites je Block, ausgeblendet in der vereinfachten Übersicht (Konsole `details on|off`, Grafikmenü in 5.1) und außerhalb des Ausschnitts. Der Renderer legt keine zweite Karte der Welt an: keine Kartentexturen, nur die Datentextur samt ihrer Kopie im Arbeitsspeicher. `playfield.ts` verbindet sie mit Kamera und Atlas und zeichnet die Vorschau der Bau-Befehle (S-2); `build-tool.ts` und `build-panel.ts` (Modul Oberfläche) setzen Ziehen, Klick, Drehen (R) und Abriss in `buildArea`, `build` und `demolish` um und zeigen bei Ablehnung den Grund mit dem Namen des Objekts. Der Katalog kommt mit dem ersten Bild einer Sitzung über S-7.
- **Regel: synchrone WebGL-Abfragen nur beim Start** (Schritt 3.15, Ursache in 3.14, `docs/research/3.14-spaete-bilder.md`): `getParameter`, `getExtension`, `getError`, `readPixels` und ähnliche Aufrufe laufen nie je Bild oder aus einem Zeitgeber. Jeder ist ein Rundlauf zum GPU-Prozess und hält den Hauptthread des Renderers an, bis der GPU-Prozess antwortet; unter ANGLE/D3D11 kostete das ein oder zwei Bildtakte. Der GPU-Name wird beim Anlegen des Spielfelds einmal gelesen (`app/renderer/gpu-name.ts`). PixiJS 8.20.1 selbst fragt nur beim Anlegen von Kontext, Shader-Programmen und Texturen ab; `readPixels` nur über `extract`, das das Spielfeld nicht nutzt (geprüft 2026-10-20).

### Modul: Oberfläche [VORLÄUFIG]

- **Reifegrad:** `[VORLÄUFIG]`, seit 2026-10-13
- **Verantwortung:** Alle Panels und Werkzeuge (Bau, Flugplaner, Flugmonitor, Personal, Verträge, Forschung, Budget, Bewertungen, Benachrichtigungen, Einstellungen, Hauptmenü, Tutorial).
- **Nicht-Verantwortung:** keine Spiellogik.
- **Technologie:** React, Tailwind CSS, TanStack Table (virtualisierte Tabellen)
- **NFRs:** Aktualisierung höchstens wenige Male pro Sekunde; darf die Bildrate des Spielfelds nicht drücken
- **3.2 / ADR-054:** `terminal-panel.ts` ergänzt vor 3.6 ein DOM-Panel wie Bau/Einstellungen: DE/EN-Lektion, sitzungsgebundene Ack-/Bereitschaftssteuerung und echte S-7-Zahlen; keine Spielregel. `main.ts` fragt höchstens zweimal pro Sekunde mit einer offenen Anfrage ab und fokussiert nach bestätigtem Neustart/Katalog/Snapshot. `playfield.ts` blendet nur COMPLETE-Gruppen 1/2 aus; Pool/Layout bleiben erhalten. Gesamtabschluss weiter offen.
- **Große Tabellen** `[BELASTBAR]` seit 2026-10-13 (Spike 1.4, Windows und macOS gemessen): nur virtualisiert (rund 46 Zeilen im DOM); bis 5.000 sortierte Zeilen bei jeder Rate, bis 20.000 bei wenigen Aktualisierungen je Sekunde; Sortierung sehr großer Tabellen nach Entscheidung in 1.7

### Modul: Audio [VORLÄUFIG]

- **Reifegrad:** `[VORLÄUFIG]`, seit 2026-10-13
- **Verantwortung:** Atmosphäre, Effekte, Musik, Durchsagen passend zu Flügen im Spiel (Bausteine oder Sprachausgabe).
- **Offene Fragen:** Verfahren für Durchsagen – Erkundung vor Umsetzung

### Modul: Plattform [BELASTBAR]

- **Reifegrad:** `[BELASTBAR]`, seit 2026-10-15, Begründung: Umsetzung 2.7 (Regel-007) mit Härtungstests (Sandbox, `contextIsolation`, Absenderprüfung, Navigation) und Rauchtest auf drei Plattformen; Messung 2.7 auf Mac M3 Pro und Referenz-PC am 2026-10-15, `docs/research/2.7-messung.md`; zuvor `[VORLÄUFIG]` seit 2026-10-13
- **Verantwortung:** Electron-Hauptprozess: Fenster, Dateisystem (Spielstände, Mods, Logs, Einstellungen), Start und Überwachung des Kern-Prozesses (Electron-Utility-Prozess, ADR-009) einschließlich Neustart nach Absturz, Vermittlung des `MessagePort` zwischen Kern-Prozess und Renderer, typisierte Preload-Schnittstelle.
- **Öffentliche Schnittstellen:** S-6 (zum Renderer), S-8 (zum Kern-Prozess, ADR-032); Datei-Teil von S-5
- **Offene Fragen:** ob der Kern-Prozess Spielstände selbst schreibt oder über die Plattform – geklärt in ADR-021: der Kern liefert die Bytes, die Plattform schreibt die Datei (S-5, S-6)
- **Nicht-Verantwortung:** keine Spiellogik, keine Oberfläche.
- **NFRs:** Electron-Härtung laut `project-context.md` Abschnitt 6
- **Aufteilung (Schritt 3.10, Stand 2026-10-25):** `main.ts` verdrahtet nur noch (Kern-Prozess mit seinen Anfragen, Fenster, Absenderprüfung, Messwerkzeug, Logdatei). Dateizugriff und Handler liegen in Modulen ohne Electron-Import, die auf echten Ordnern getestet sind: `files.ts` (Hilfen, Dateioperationen der Logdatei), `save-files.ts` und `saves-service.ts` (`saves.*`, Autosave), `settings-file.ts` und `settings-service.ts` (`settings.*`, `lang.texts`), `packs-file.ts` und `packs-service.ts` (`packs.*`, `lang.list`), `operation-lock.ts` (Gleichzeitigkeit nach S-6). S-6 und S-8 unverändert.
- **Umsetzung (Schritt 2.7, Stand 2026-10-14):** `app/src/main/main.ts` vermittelt je geladener Seite einen frischen Port (`MessageChannelMain`), startet den Kern-Prozess nach einem Absturz neu (höchstens 3-mal in 60 s, `restartDecision`) und meldet das Ende über `core:exit`; Absenderprüfung jedes IPC-Aufrufs mit `isTrustedSender` (Hauptframe, Fenster-ID, Startseite per URL-Parser); Navigation per URL-Parser (`isAllowedNavigation`); in Release-Builds Entwicklerwerkzeuge aus und Menü ohne „Reload" (`menuTemplate`). Preload `app/src/main/preload.cts` (CommonJS wegen Sandbox). Befehlszeilen-Schalter für den Kern: `--scenario=openHall|referenceTerminal`, `--persons=`, `--threads=`, `--background-threads=`, `--map-size=1536|2048`.

### Modul: Inhalte & Mods [BELASTBAR] (Lader)

- **Reifegrad:** Lader `[BELASTBAR]` seit 2026-10-18 (Umsetzung 2.4 nach Regel-007, ADR-025, ADR-026; getrennte Prüfung `docs/research/2.4-getrennte-pruefung.md`); Mod-Verwaltung `[VORLÄUFIG]` (6.1); Code-Mods `[OFFEN]`
- **Verantwortung:** Laden und Validieren von Datenpaketen (Flugzeugtypen, Airlines, Lackierungen, Objekte, Fahrzeuge, Forschungsbaum, Sprachpakete); Mod-Verwaltung; Grafik-Pipeline (SVG → Atlanten in mehreren Auflösungen im Build).
- **Abhängigkeiten (extern):** `serde_json`, `serde_path_to_error`, `semver`; `schemars` nur für die Schema-Dateien (Feature `schema`); ADR-025
- **Umsetzung (Schritt 2.4):** `core/src/datapack/` im Kern-Crate (kein Anbindungscode, Regel-006): `scan.rs` (Grenzen-Vorprüfung vor dem Parsen), `files.rs` (Aufzählen und Lesen), `model.rs` (Dateiformat als Rust-Typen), `load.rs` (Manifeste, Abhängigkeiten, Ladereihenfolge, Inhalt in zwei Stufen), `catalog.rs` (Katalog der Sitzung), `schema.rs` (Schema-Dateien). Basis-Datenpaket `content/base/` (Objekttypen `base:floor_concrete`, `base:wall_concrete`, `base:bench`), Schema-Dateien `content/schema/` aus `npm run gen:schema`, beides im Programmpaket. Die Simulation hält den Katalog der Sitzung (`Simulation::content`); `build` und `buildArea` lehnen IDs ab, die nicht geladen sind (`unknownContent`). Brücke: Start-Optionen `basePack`, `userPacks`, `activePacks`, Methoden `packs()` und `setActivePacks()`. Tests `core/tests/datapacks.rs` (26 Fälle, darunter fehlerhafte Pakete, Junctions unter Windows, Links und harte Links unter Unix), Coverage `core/src/datapack/` 90,5–100 % Lines je Datei.
- **Grafik-Pipeline (Schritt 2.10, ADR-008, ADR-033):** Werkzeug-Crate `tools/assets` (Rust, resvg 0.48.1, nur im Build) rastert die SVG-Quellen aus `assets/graphics/base/` (außerhalb des Paketordners, nicht ausgeliefert; S-4 unverändert), die Ersatzgrafik und das Programmsymbol; Atlasseiten bis 2.048 px mit 1-px-Rand in drei Stufen, Bildliste `app/renderer/atlas/atlas.json`, Symbol `build/icon.png`. `npm run build:assets` läuft in `npm run build`. Regeln der Quellen: `docs/stilleitfaden.md`, geprüft von `scripts/assets.mjs`.
- **Offene Fragen:** Code-Mods (z. B. JavaScript-Plugins mit Sandbox) – eigene Erkundung

### Modul: Lokalisierung [BELASTBAR]

- **Reifegrad:** `[BELASTBAR]`, seit 2026-10-19 (Umsetzung 2.6, Regel-007; vorher `[VORLÄUFIG]` seit 2026-10-13)
- **Verantwortung:** Deutsch und Englisch zum Start, weitere Sprachen als Sprachpakete; Texte der Simulation werden als Schlüssel übergeben, die Präsentation übersetzt.
- **Nicht-Verantwortung:** kein Laden oder Prüfen von Dateien (das leisten Inhalte & Mods im Kern-Prozess, S-4); keine Spiellogik.
- **Schnittstellen (ADR-031):** Sprachpakete sind die Inhaltsart `lang/` in Datenpaketen (S-4); der Renderer holt Sprachliste und Texte über S-6 `lang.list`/`lang.texts`, die gewählte Sprache über `settings.*`. Die Sprachdateien des Basispakets sind zusätzlich beim Build eingebunden, damit Meldungen ohne laufenden Kern lesbar sind.
- **Umsetzung (2.6):** `app/renderer/i18n.ts` (`Localizer`, `loadTexts`, eingebundene Basis-Texte), Einstellungs-Panel `app/renderer/settings-panel.ts`; Konsole und Leistungsanzeige bleiben englische Entwicklerwerkzeuge.
- **Technologie:** eigenes Modul ohne Bibliothek (ADR-031): Nachschlagen mit Rückfall gewählte Sprache → Englisch → Schlüssel, Platzhalter `{name}` nur als Text eingesetzt (S-3), Zahlen über `Intl.NumberFormat`.

<!-- ANCHOR:schnittstellenvertraege -->
## 4. Schnittstellenverträge

Ausgelagert nach [`docs/architecture-schnittstellen.md`](architecture-schnittstellen.md) (ADR-036). Dort stehen die gemeinsamen Grundlagen und die Verträge mit Eingabe, Ausgabe, Fehlern und Versionierung sowie das Änderungsprotokoll für additive Ergänzungen (Regel-008). Reifegrade: Abschnitt 9.

- Gemeinsame Grundlagen der Schnittstellen S-1 bis S-7 [BELASTBAR]
- Schnittstelle: S-1 Zustandspuffer (Kern → Präsentation) [BELASTBAR]
- Schnittstelle: S-2 Befehlskanal (Präsentation → Kern) [BELASTBAR]
- Schnittstelle: S-3 Ereignisstrom (Kern → Präsentation) [BELASTBAR]
- Schnittstelle: S-7 Abfrage (Präsentation → Kern → Präsentation) [BELASTBAR]
- Schnittstelle: S-4 Datenpaket-Schema (Inhalte → Kern) [BELASTBAR]
- Schnittstelle: S-5 Spielstand-Format [BELASTBAR]
- Schnittstelle: S-6 Plattform-API (Präsentation ↔ Plattform) [BELASTBAR]
- Schnittstelle: S-8 Kern-Prozess-Steuerung (Plattform ↔ Kern-Prozess) [BELASTBAR]

<!-- ANCHOR:datenfluss -->
## 5. Datenfluss

### Flow: Simulationsschritt und Darstellung [VORLÄUFIG]

1. Die Präsentation schickt Befehle des Spielers über S-2.
2. Zu Beginn eines Simulationsschritts verarbeitet der Takt alle eingegangenen Befehle.
3. Die Kern-Module schreiben ihren Teil des Weltzustands fort, parallel wo möglich.
4. Der Takt schreibt den sichtbaren Zustand in den freien Puffer von S-1 und gibt ihn frei; Ereignisse gehen über S-3.
5. Die Präsentation liest je Bild den jüngsten freigegebenen Puffer und zeichnet; die Oberfläche aktualisiert Panels gedrosselt.

**Fehlerpfade:** Schafft der Kern das Zeitbudget nicht, sinkt das tatsächliche Simulationstempo, und der Kern meldet den Rückstand über S-3 (Leistungswarnung). Die Darstellung bleibt flüssig, weil sie nicht auf den Kern wartet.

### Flow: Bauaktion [VORLÄUFIG]

1. Der Spieler platziert ein Objekt; das Spielfeld zeichnet es sofort als Vorschau und schickt einen Bau-Befehl (S-2).
2. Welt & Bau prüft Zulässigkeit und Kosten und legt den Bauauftrag an; sichtbar im nächsten Bild.
3. Welt & Bau meldet den Änderungsbereich an Wegfindung und Verkehr.
4. Wegfindung und Verkehr aktualisieren betroffene Wegweiser und Graphen im Hintergrund.

**Fehlerpfade:** Unzulässiger Bau wird mit Grund abgelehnt (S-3). Neu unerreichbare Ziele werden mit Ursache gemeldet.

### Flow: Erster Start mit Benchmark [VORLÄUFIG]

1. Die Plattform erkennt den ersten Start.
2. Der Kern lädt das Benchmark-Szenario und lässt den Flughafen im Zeitraffer wachsen; Benchmark & Leistung misst Simulationszeit, Spielfeld die Bildrate.
3. Die Oberfläche zeigt das Ergebnis mit unverbindlicher Empfehlung zur Kartengröße.

**Fehlerpfade:** Abbruch durch den Spieler ist jederzeit möglich; der Benchmark kann später aus den Einstellungen wiederholt werden.

<!-- ANCHOR:nicht-funktionale-anforderungen -->
## 6. Nicht-funktionale Anforderungen

### Performance

- **Gesamtsystem:** 60 Bilder pro Sekunde im Referenzszenario auf der Zielhardware; Simulation ohne Rückstand bei höchster Spielgeschwindigkeit; mindestens 10.000 Personen. Geteilt nach ADR-017: Simulationsschritt mit 10.000 Personen, Wegweiser 768² × 5 (Terminal, nach ADR-020 in Blöcken in einer Welt 2048²) und Übergabe S-1 `[BELASTBAR]` seit 2026-10-13 – Spike 1.5 auf Referenz-PC und Mac M3 Pro (ADR-014); Linux in 7.2 (ADR-011), echte 8-Kern-Hardware spätestens 4.1. Darstellung statischer Objekt-Sprites (Atlas-Stufe 8 px je Zelle) mit Zonen und 10.000 Personen `[BELASTBAR]` seit 2026-10-19 – Messung 2.10 auf Referenz-PC und Mac M3 Pro (ADR-034). Atlas-Stufen 16/32 px je Zelle und Atlanten mit 512 Grafiken mit Weltdarstellung `[BELASTBAR]` für macOS seit 2026-10-20 (Messung 3.8, ADR-038), für Windows `[VORLÄUFIG]` bis 3.14 (späte Bilder auf dem Referenz-PC); bewegte Sprites und Last durch Fahrzeuge, Flugzeuge, Gepäck, Personal `[VORLÄUFIG]` – vor 3.4/5.5 und im Referenzszenario 4.1
- **Bauen:** Bauaktion im nächsten Bild sichtbar `[BELASTBAR]` seit 2026-10-26 – vorläufiges Zeichnen im Fenster mit Abgleich über die Befehlskennung (S-2, ADR-021), umgesetzt in 3.1b; im ersten gerenderten Bild auf Referenz-PC und Mac (ADR-044); vorher `[VORLÄUFIG]`, in 1.5 nach 2–6 Bildern, weil erst nach Bestätigung durch den Kern gezeichnet
- **Langzeit:** konstante Rechenzeit und Speicher pro Simulationsschritt über lange Spielzeit `[BELASTBAR]` seit 2026-10-13 – 10-Minuten-Läufe in Spike 1.5 ohne Anstieg (ADR-014)
- **Oberfläche:** gedrosselte Aktualisierung, virtualisierte Listen `[VORLÄUFIG]`

### Skalierung

- **Horizontal skalierbare Module:** nicht anwendbar (lokales Einzelspieler-Spiel) `[BELASTBAR]`
- **Vertikal (Mehrkern):** Kern-Module parallelisieren über alle verfügbaren Kerne; Ziel 8 Kerne der Referenzhardware `[VORLÄUFIG]`

### Security

- **Bedrohungsmodell:** manipulierte Spielstände und Mod-Dateien; schädliche Mods (bei späteren Code-Mods); nicht betrachtet: Mehrspieler-Betrug (kein Mehrspieler) `[VORLÄUFIG]`
- **Schutzmaßnahmen:** Schema-Validierung beim Laden; Mods nur als Daten; Electron-Härtung; keine entfernten Inhalte; Lizenz- und Schwachstellenprüfung der Abhängigkeiten in der CI
- **Sensitive Datenflüsse:** keine

### Observability

- **Logging:** lokale Logdatei, Level `INFO` in Releases, `DEBUG` in Entwicklungs-Builds
- **Metriken:** Bildrate, Rechenzeit pro Simulationsschritt, Rückstand, Speicher; sichtbar in einer Leistungsanzeige
- **Tracing:** nicht vorgesehen

### Datenschutz

Keine personenbezogenen Daten, keine Telemetrie. Abschnitt entfällt im Übrigen.

<!-- ANCHOR:datenmodell -->
## 7. Datenmodell

Grobübersicht der wichtigsten Entitäten. Alle Entitäten `[VORLÄUFIG]`; interne Datenhaltung im Kern: je Objektart getrennte Felder heiß/kalt, kein ECS-Paket (ADR-010, `[BELASTBAR]` seit ADR-014).

**Weltmaßstab und Zeit (ADR-020):**

| Größe | Festlegung |
|---|---|
| Zelle | 2 m × 2 m; ein Raster für Gebäude, Straßen, Vorfeld, Rollwege und Bahnen |
| Kartengrößen | normal 1536 × 1536, groß 2048 × 2048 Zellen (3,1 bzw. 4,1 km), fünf Etagen |
| Speicherung | Blöcke von 32 × 32 Zellen je Etage; Erdgeschoss voll, übrige Etagen und Wegweiser nur in belegten bzw. begehbaren Blöcken |
| Abmessungen | echte Maße als Datenwerte; Richtwert große Bahn 3.000 m = 1.500 Zellen, Stellplatz Mittelstrecke rund 20 × 20 Zellen |
| Bewegung | Personen auf dem Raster (Wegweiser); Fahrzeuge und Flugzeuge auf Wegenetzen (Fahrspuren, Rollweg-Knoten, Bahnen) im Weltzustand |
| Vorfeld | für Fluggäste und Besucher nur auf gebauten Vorfeld-Gehwegen begehbar; Vorfeldpersonal zusätzlich auf Stellplatzflächen, Bauarbeiter auf allen Bodenflächen außer Bahnen in Betrieb (ADR-037) |
| Bauten (ADR-042) | Böden und Wände als Bodenbelag und Wandart je Zelle (Nummer in der Typtabelle des Moduls), Einzelobjekte als Datensätze mit Handle; höchstens 1.000.000 Objekte und 65.534 Typen je Welt; Bauen nur im Erdgeschoss bis 5.2 |
| Flächenart und Zugang (ADR-037) | Flächenart und Merkmal Personalzone je Zelle im Flag-Byte; Zugangsprofil je Ziel; Querungen nach Querungszustand des Verkehrs |
| Zeit | Tick = 1/3 Spielsekunde; 1× = 60 Ticks/s (Spieltag 72 min), 2× = 120, 3× = 180 (Spieltag 24 min) |
| Leistungsmaßstab | Terminal 768² × 5 aus Spike 1.5, eingebettet in eine Welt 2048² |

```mermaid
erDiagram
  Flughafen ||--|{ Etage : hat
  Etage ||--|{ Kachel : besteht_aus
  Kachel }o--o| Zone : gehoert_zu
  Etage ||--o{ Objekt : enthaelt
  Objekt }o--|| Objekttyp : ist
  Raum ||--|{ Objekt : umfasst
  Flughafen ||--o{ Bahn : hat
  Flughafen ||--o{ RollwegKnoten : hat
  Flughafen ||--o{ Wegenetz : hat
  Wegenetz ||--o{ RollwegKnoten : verbindet
  Flughafen ||--o{ Stellplatz : hat
  Airline ||--o{ Vertrag : schliesst
  Vertrag ||--o{ Flug : erzeugt
  Flug }o--|| Flugzeugtyp : nutzt
  Flug }o--o| Stellplatz : belegt
  Flug ||--o{ Passagier : befoerdert
  Passagier ||--o{ Gepaeckstueck : besitzt
  Flughafen ||--o{ Personal : beschaeftigt
  Flughafen ||--o{ Fahrzeug : besitzt
  Fahrzeug }o--|| Fahrzeugtyp : ist
```

Flugzeugtyp, Objekttyp, Fahrzeugtyp und Airline stammen aus Datenpaketen (S-4). Das Modell muss Fracht als spätere Erweiterung aufnehmen können (ADR-006): Die Ladungsart (`LoadKind`: `passengers`, `freight`) ist seit Schritt 2.3 Teil des Schemas und hängt an den Zielen; Fracht hat keine Spielmechanik (FR-046, FR-048). Der Typ wird mit ts-rs nach TypeScript erzeugt.

<!-- ANCHOR:verworfene-alternativen -->
## 8. Verworfene Alternativen

- **Godot 4 + C# als Stack:** gute Alternative mit echter Spiele-Engine, aber schwächer bei oberflächenlastigen Spielen und KI-Unterstützung als die gewählte Web-Präsentation; bleibt Rückfalloption für die Darstellung mit Rust-Kern (über godot-rust) – siehe ADR-002
- **Bevy (Rust, ECS):** häufige Umbauten, kein Tabellen-Element, Mod-Skripte nur experimentell, ein Kolonie-Spiel-Team wechselte 2025 aus genau diesen Gründen weg – siehe ADR-002
- **Eigenbau mit .NET + MonoGame/FNA:** Oberfläche, Werkzeuge und Mod-Lader komplett selbst zu bauen – siehe ADR-002
- **Unity:** proprietärer Editor mit Konto für Mitwirkende – siehe ADR-002
- **Tauri statt Electron:** unzuverlässiges WebGL unter Linux (WebKitGTK), drei verschiedene Browser-Kerne zu testen – siehe ADR-002
- **Stride, Fyrox:** Windows-zentrierter Editor bzw. sehr junge 1.0 mit einem Hauptentwickler – siehe ADR-002
- **Wegsuche pro Person (A*) als Hauptverfahren:** skaliert mit der Zahl der Personen, Ursache der Leistungsprobleme des Originals – siehe ADR-004
- **Spiellogik in TypeScript:** würde die Trennung aufweichen und Leistung kosten – siehe ADR-003
- **Inkrementelle Reparatur der Wegweiser:** gleiche Wege, aber bei Türen langsamer und fünffacher Speicher – siehe ADR-010
- **Fester Übernahme-Tick für Wegweiser im normalen Spiel:** Stocken nach Umbauten, widerspricht „Bauen ohne Wartezeit"; nur als Prüfmodus für Tests – siehe ADR-010
- **Hierarchische Wegweiser in Sektoren:** für die gewählte Kartengröße (Referenzszenario mit Reserve) nicht nötig – siehe ADR-010
- **ECS-Paket für den Weltzustand:** neue Abhängigkeit ohne gemessenen Vorteil – siehe ADR-010
- **Fachmodule nur als Ordner, Spielstand und Prüfung zentral:** jede neue Objektart bräuchte weiter vier passende Stellen in zentralen Dateien (Befund 6) – siehe ADR-039
- **Wirkungen zwischen Fachmodulen als Rückgabewerte, die der Takt weiterreicht:** Empfehlung der KI, vom Projektinhaber zugunsten der internen Ereignis-Warteschlange nicht gewählt; als Ergänzung jederzeit möglich – siehe ADR-039
- **Einzelweg-Suche (A*) je Fahrt für Personal:** im Terminal Median 18–61 ms, p99 bis 272 ms je Fahrt, weit über dem Zeitbudget eines Simulationsschritts – siehe ADR-037
- **Ein Feldsatz für alle Personengruppen:** Bauarbeiter-Flächen ziehen jedes Feld über das ganze Erdgeschoss (444 MB, 9–11 s) – siehe ADR-037
- **Wirkung eines Objekttyps aus seiner ID im Code** oder aus dem Namen der Inhaltsdatei: verstößt gegen Regel-003 (Inhalte sind Daten), Mods könnten keine eigenen Böden anlegen, die Regel wäre nicht im Schema prüfbar – siehe ADR-042
- **Bodenbelag und Wandart direkt als Katalog-Index im Kern:** die Reihenfolge des Katalogs ändert sich mit jedem Paket (S-5); der Spielstand bräuchte eine Umrechnung aller Blöcke beim Laden und Speichern, statt die Tabelle der Typen einmal zu speichern – siehe ADR-042 (Technisch)
- **Bauen mit Sofortwirkung, Bauarbeiter nur als Kulisse:** kein simulierter Bau wie im Original, FR-011 nur dem Wort nach erfüllt – siehe ADR-045 (Option 1B)
- **Bauarbeiter vom Kartenrand oder an einer fest vorgegebenen Anlieferstelle:** weicht vom Spielprinzip ab und müsste mit den Lkw in 3.4 umgebaut werden bzw. lässt den Spieler den Ort nicht wählen – siehe ADR-045 (Optionen 2B, 2C)
- **Leere, die Bauarbeiter betreten dürfen, statt Gelände:** eine Zellart mit zwei Bedeutungen, jede Prüfung auf `WALL` müsste die Gruppe kennen – siehe ADR-045 (Option 3B)
- **Kern als WebAssembly mit einem Thread:** nur ein Prozessorkern, bei schwerer Last 3,9 × langsamer als nativ mit 4 Threads – siehe ADR-009
- **Kern als WebAssembly mit mehreren Threads:** derzeit nur mit Nightly-Rust baubar, 1,37–1,50 × langsamer als nativ; nicht endgültig verworfen, sondern zurückgestellt: Neubewertung in Fahrplan-Schritt Q.2 – siehe ADR-009

<!-- ANCHOR:reifegrad-uebersicht -->
## 9. Reifegrad-Übersicht (Stand vom 2026-10-28, Schritt 3.1c)

| Bestandteil | Reifegrad | Seit | Validiert durch / wartet auf |
|---|---|---|---|
| Plattformen Windows, Linux, macOS | BELASTBAR | 2026-10-13 | harte Randbedingung (Vision) |
| Lokale Desktop-Anwendung ohne Server | BELASTBAR | 2026-10-13 | harte Randbedingung (Vision) |
| Pattern Kern/Präsentation (ADR-003) | BELASTBAR | 2026-10-13 | Spikes 1.1–1.5, ADR-014 |
| Stack Electron/TypeScript/PixiJS/React + Rust (ADR-002) | BELASTBAR | 2026-10-13 | Leistungsnachweis 1.5 auf Referenz-PC und Mac M3 Pro, ADR-014; Auflagen: Linux 7.2, schwache integrierte Grafik 5.8 |
| Betriebsart des Rust-Kerns (napi-rs, Utility-Prozess) | BELASTBAR | 2026-10-13 | ADR-009; Leistungsnachweis 1.5, ADR-014; Linux 7.2 |
| Datenmodell und Parallelisierung im Kern | BELASTBAR | 2026-10-13 | ADR-010; Leistungsnachweis 1.5 (Schritt 0,4–0,8 ms bei 10.000 Personen), ADR-014; Weltmaßstab, Blöcke und Wegenetze nach ADR-020 (Messung 2.8); Block-Speicherung bestätigt durch Umsetzung und Benchmark in 2.3 (101 MB, 1,1–1,2 s für 64 Ziele auf 4 vCPU); Personengruppen, Flächenarten und Zugangsprofile nach ADR-037 (Messung 3.7 mit dem Produktions-Code, Umsetzung 3.1, 3.2); Bauaufträge, Anlieferstellen und Bauarbeiter als Objektarten, Gelände in neuen Karten, eine Topologie je Feldsatz nach ADR-045 (Umsetzung 3.1c, `core/tests/construction.rs`) |
| Wegfindung per Wegweiser-Prinzip (ADR-004, ADR-010, ADR-013) | BELASTBAR | 2026-10-13 | Spike 1.2; Leistungsnachweis 1.5 mit 768² × 5 auf Referenz-PC und Mac, ADR-014; Luftseite im Raster, Speicherung in Blöcken (ADR-020); Satz der Bauarbeiter in derselben Neuberechnung nach ADR-045, auf dem Runner (4 vCPU) beide Sätze 1,9 s, Bauarbeiter allein 0,18 s (Grenze 4 s, CI 3.1c); [3.11](../spikes/3.11-suche-feinwege/README.md): begrenzte Suche und geteilte lokale Feinwege im Spike untersucht; Integration in 3.3 und Lastprüfung in 4.1 offen |
| S-1 Zustandspuffer | BELASTBAR | 2026-10-13 | Spike 1.3 auf Referenz-PC (Windows, 60 Bilder/s) und Mac M3 Pro (120 Bilder/s); Linux in 7.2 (ADR-011); fortgeschrieben additiv durch ADR-045 (Zustand im Zellwert und Objekt, Gruppen-Nummern; Umsetzung 3.1c) |
| S-2 Befehlskanal, S-3 Ereignisstrom, S-7 Abfrage | BELASTBAR | 2026-10-13 | ADR-021 (Entwurf 2.9, getrennte Prüfung), fortgeschrieben durch ADR-032 (Sammelprüfung 2.11: Katalog, Parameter `{ key }`, Wörterbuch, `sessionEnded` gestrichen); S-2 und S-3 im Kern umgesetzt in 2.2 (Tests `core/tests/commands.rs`, `time.rs`); Anbindung an den Port und S-7 umgesetzt in 2.7 (Tabellenabfrage 1.000 Zeilen im Median 1,6–3,8 ms gemessen); Bedeutung von `build` und `buildArea` (Bauaufträge) und `game.new` mit Gelände durch ADR-045, umgesetzt in 3.1c (`core/tests/construction.rs`) |
| Modul Welt & Bau (Grundraster) | BELASTBAR | 2026-10-14 | Umsetzung 2.3 (Regel-007), Wegweiser gleich dichter Referenz, Benchmark im CI-Job „Kern-Benchmark“ (ADR-023); Bauen mit Wirkung 3.1; Bauaufträge und Anlieferstellen 3.1c (ADR-045) |
| Modul Brücke | BELASTBAR | 2026-10-15 | Umsetzung 2.7 (Regel-007, ADR-024), Bildformat S-1 mit Dreifachpuffer, Port-Protokoll; Messung 2.7 auf Mac M3 Pro und Referenz-PC am 2026-10-15, `docs/research/2.7-messung.md`: 180 Ticks/s mit 10.000 Personen, Bild an der Grenze des Bildschirms |
| Modul Plattform | BELASTBAR | 2026-10-15 | Umsetzung 2.7 (Regel-007), Härtung durch Tests belegt, Rauchtest auf drei Plattformen, gepackte Programme auf Mac und Windows gemessen; Linux auf echter Hardware 7.2 (ADR-011) |
| Modul Takt & Weltzustand | BELASTBAR | 2026-10-13 | Umsetzung 2.2 (Regel-007), Prüfmodus bitgleich über Threadzahlen, Kern-Benchmark als CI-Gate (ADR-022); Struktur der Fachmodule mit interner Ereignis-Warteschlange per ADR-039 fortgeschrieben, Umbau 3.9 mit wertgleicher Zustands-Prüfsumme |
| S-4 Datenpaket-Schema | BELASTBAR | 2026-10-13 | ADR-021; bestätigt durch die Umsetzung in 2.4 (ADR-025, `core/tests/datapacks.rs`, Präzisierungen in Abschnitt 4); `work` und `deliveryPoint` additiv nach ADR-045 (3.1c, `core/tests/datapacks.rs`) |
| Modul Inhalte & Mods (Lader) | BELASTBAR | 2026-10-18 | Umsetzung 2.4 (Regel-007, ADR-025, ADR-026): Lader mit Grenzen, Pfadprüfung und zweistufiger Prüfung, 26 Integrationstests mit fehlerhaften Paketen (Junctions unter Windows in der CI), Rauchtest mit Mod-Paket auf drei Plattformen, getrennte Prüfung mit Erledigung aller Befunde (`docs/research/2.4-getrennte-pruefung.md`); Restrisiken dort; Mod-Verwaltung 6.1 |
| Passagier-Minimalfluss (3.2) | BELASTBAR | 2026-11-30 | ADR-054/055, unabhängiger C5-Abgleich mit nachgeprüfter Kantenkorrektur, drei Plattformen in CI auf Merge `3e0987c`; [Nachweismatrix](research/3.2-nachbesserung-nachweise.md) |
| S-5 Spielstand-Format | BELASTBAR | 2026-10-13 | ADR-021, ADR-027, ADR-030; bestätigt durch die Umsetzung in 2.5 (`core/tests/savegame_roundtrip.rs`: gleiche Zustands-Prüfsumme nach Laden, auch während einer Neuberechnung; beschädigte und manipulierte Dateien ohne Absturz; Rauchtest auf drei Plattformen; getrennte Prüfung `docs/research/2.5-getrennte-pruefung.md`); Grenzen nachmessen in 4.1; Format 4 mit Aufträgen und Bauarbeitern nach ADR-045 (3.1c, Rundlauf in `core/tests/construction.rs`) |
| Modul Lokalisierung | BELASTBAR | 2026-10-19 | Umsetzung 2.6 (Regel-007, ADR-031): Sprachpakete `lang/` im Lader mit Grenzen und Tests (`core/tests/lang.rs`), Deutsch und Englisch mit Abdeckung aller Schlüssel, Sprachwechsel ohne Neustart und Sprachpaket aus dem Ordner `packs` im Rauchtest auf drei Plattformen, getrennte Prüfung (`docs/research/2.6-getrennte-pruefung.md`); Gesamtgrenze über alle Pakete in 6.1 |
| S-6 Plattform-API | BELASTBAR | 2026-10-13 | ADR-021, ADR-026, ADR-028, ADR-029, ADR-031, ADR-032 (`game.new` ab 3.1); Grundgerüst umgesetzt in 2.7 (`app.*`, `measure.*`), `packs.*` in 2.4, Fehlerform, `saves.*`, `logs.*` und `onCoreExit` mit `restarting` in 2.5 (Rauchtest mit erzwungenem Absturz des Kern-Prozesses); `settings.*` und `lang.*` in 2.6 (ADR-031, Rauchtest mit Sprachwechsel und Sprachpaket) |
| S-8 Kern-Prozess-Steuerung | BELASTBAR | 2026-10-19 | ADR-032: beschreibt den in 2.4–2.6 umgesetzten Kanal Hauptprozess ↔ Kern-Prozess (Prüfung beider Seiten, Tests `core-status.test.ts`, Rauchtest auf drei Plattformen) |
| Weltdarstellung im Spielfeld (Raster, Bauten, Zonen) | BELASTBAR | 2026-10-20 | ADR-038: Blöcke im Bild (S-1 Layout 2) und Datentextur mit Shader, gemessen in 3.8 auf Referenz-PC und Mac gegen Abruf über S-7 und vorgerenderte Blöcke (`docs/research/3.8-weltdarstellung.md`); vorher `[OFFEN]` seit 2026-10-19 (ADR-032, L-1) |
| Speicher der Weltdarstellung | BELASTBAR | 2026-10-26 | ADR-044: Akzeptanzkriterium aus ADR-038 (höchstens +256 MB gegenüber 2.10, alle Prozesse ab 40 s) in 3.1b auf beiden Rechnern eingehalten: Referenz-PC höchstens 671 MB (Schwelle 811), Mac höchstens 849 MB (Schwelle 930; danach höchstens 711 MB), möbliertes Referenz-Terminal mit 20.000 Objekten und 10.000 Personen, 26 Datentexturen mit 26,1 MB (`docs/research/3.1b-messung.md` Abschnitt 5; Nachmessung 641 bzw. 841 MB); vorher `[VORLÄUFIG]` seit 2026-10-20 (ADR-038, Prototyp auf dem Mac bis +339 MB); Nachmessung im Referenzszenario 4.1 |
| Oberfläche mit großen Tabellen | BELASTBAR | 2026-10-13 | Spike 1.4 auf Referenz-PC (Windows) und Mac M3 Pro: virtualisiert bis 5.000 sortierte Zeilen ohne Einfluss auf die Bildrate, bis 20.000 bei wenigen Aktualisierungen/s; Bedingungen: Virtualisierung Pflicht; Abfrage-Schnittstelle S-7 mit Sortierung im Kern (ADR-021), fachliche Tabellen ab 3.6 (ADR-016); Linux in 7.2 (ADR-011) |
| Grafik-Pipeline (SVG → Atlanten, ADR-008, ADR-033) | BELASTBAR | 2026-10-19 | Umsetzung 2.10: `tools/assets` mit 7 cargo-Tests, Prüfer `scripts/assets.mjs`, Atlanten in jedem `npm run build`; CI-Lauf 39290398392 grün auf drei Plattformen, Rauchtest lädt die Atlanten unter der CSP (`data-atlas`); vorher `[VORLÄUFIG]` seit 2026-10-13 (ADR-008); Grafiken in Mods 6.1 |
| Verpackung für drei Plattformen | VORLÄUFIG | 2026-10-13 | Schritt 1.6 erledigt (Bau und Start auf allen drei Plattformen); bleibt vorläufig: unsigniert (Entscheidung 7.1), Linux-Sandbox (7.2) |
| Verkehr, Blockadevermeidung | VORLÄUFIG | 2026-10-13 | Erkundung 3.12 vor 3.4 (ADR-036); Querungen im Wechsel nach ADR-037 |
| Aufgabenfelder für wechselnde Einzelziele des Personals | VORLÄUFIG | 2026-10-20 | ADR-037; Vermeiden doppelter Zuteilung offen, Entscheidung in 5.6 |
| Code-Mods | OFFEN | 2026-10-13 | eigene Erkundung |
| NFR Performance: Simulationsschritt, Wegweiser, Übergabe S-1, Langzeit | BELASTBAR | 2026-10-13 | Leistungsnachweis 1.5, ADR-014, Grenze nach ADR-017; Linux 7.2, echte 8-Kern-Hardware spätestens 4.1 |
| NFR Performance: Darstellung statischer Objekt-Sprites (Atlas-Stufe 8 px je Zelle) mit Zonen und 10.000 Personen, Windows und macOS | BELASTBAR | 2026-10-19 | ADR-034: Messung 2.10 auf Referenz-PC (59,9–60,0 Bilder/s bei 60 Hz) und Mac M3 Pro (119,1–120,1 Bilder/s bei 120 Hz) mit 20.000 Sprites, `docs/research/2.10-messung.md`; Schrittzeit-Spitzen auf Apple-Chips in 3.13 (vorgezogen aus 4.3, ADR-036) |
| NFR Performance: Weltdarstellung mit Atlas-Stufen 16/32 px je Zelle und Atlanten mit 512 Grafiken, 20.000 Objekten und 10.000 Personen, macOS | BELASTBAR | 2026-10-20 | ADR-038: Messung 3.8 auf Mac M3 Pro, 119,8–120,0 Bilder/s, Bildabstand p99 ≤ 11,7 ms in allen Ansichten (`docs/research/3.8-ergebnisse/`) |
| NFR Performance: dasselbe unter Windows | BELASTBAR | 2026-10-20 | Schritt 3.15 nach Antwort des Projektinhabers: Ursache der späten Bilder in 3.14 belegt (synchrone Abfrage des GPU-Namens alle 250 ms, `docs/research/3.14-spaete-bilder.md`), GPU-Name einmal gelesen; Welt-Nachmessung am Prototyp mit Korrektur 0,01 % späte Antworten, Bildabstand p99 17,3–18,1 ms; Messung auf dem Stand für `main` (`41786ec`) 0 späte Antworten, p99 17,3–17,5 ms, 59,9–60,0 Bilder/s (`docs/research/3.15-messung.md`). Auflage: Nachmessung mit der Weltdarstellung auf `main` in 3.1, sonst zurück auf `[VORLÄUFIG]`; vorher `[VORLÄUFIG]` seit 2026-10-20 (ADR-038); Auflage erfüllt durch die Nachmessung 3.1b mit der Weltdarstellung (2026-10-26, ADR-044): 59,9–60 Bilder/s, Bildabstand p99 17,3–17,8 ms, 0 späte Antworten in allen 20 Fenstern; die erste Messung hatte ein gestörtes Fenster (Bildschirm-Standby) |
| NFR Performance: bewegte Sprites und Last durch Fahrzeuge, Flugzeuge, Gepäck, Personal; Linux; integrierte Grafik | VORLÄUFIG | 2026-10-13 | ADR-017, geteilt durch ADR-034 und ADR-038; Verkehr vor 3.4 und 5.5, Referenzszenario 4.1, Linux 7.2, integrierte Grafik 5.8 |
| NFR Bauaktion im nächsten Bild | BELASTBAR | 2026-10-26 | ADR-044: vorläufige Zeichnung nach S-2 im ersten gerenderten Bild nach der Bauaktion (`previewFramesMax` = 1 in allen 20 Fenstern auf Referenz-PC und Mac, 3.1b-Nachmessung), Wirkung im Kern bis zum Bild höchstens 33 ms (FR-011 < 100 ms); gemessen ist das gerenderte Bild, nicht der Bildwechsel der Anzeige (`docs/research/3.1b-messung.md` 4a, 5.3–5.5); vorher `[VORLÄUFIG]` seit 2026-10-13 (1.5: 2–6 Bilder; 2.7: 1–3 Bilder ohne vorläufiges Zeichnen) |

### Letzter Abgleich mit dem Code

Erster unabhängiger Bestandsabgleich am 2026-11-05, Basis `b16167c`, ADR-050. Ursprünglich nur statisch; spätere begrenzte Nachprüfungen stehen je Zeile. Keine erneute Gesamt- oder Sicherheitsabnahme aller Module. Bericht mit Belegen und bestandenen isolierten Fehlerproben: [Q.10](research/q.10-methodik-abgleich.md). Bisherige Reifegrade bleiben als historische Entscheidungen sichtbar; keine neue Beförderung bei offenen mittleren Befunden.

| Modul / Bestandteil | Letzter Abgleich | Ergebnis und Landeplatz |
|---|---|---|
| Takt & Weltzustand | 2026-11-05, N3 auf `9bba166` | ursprüngliche Reihenfolge ohne weitere gefundene Abweichung; mitbetroffener Personen-Hash/Restore K2 in N3 korrigiert und nachgeprüft |
| Welt & Bau | 2026-11-05, N3 auf `9bba166` | FIFO-Verantwortung K4 durch ADR-051 bestätigt, Stationsvalidierung ergänzt; [N3-Nachweise](research/q.10-n3-umsetzung.md) |
| Personen | 2026-11-06, C5 auf `a43f95e`, Korrektur `9c34292` | A1–A6 nachgebessert, mittlerer C5-Kantenbefund korrigiert/nachgeprüft; [Umfang/Nachweise](research/3.2-nachbesserung-nachweise.md). Linux-Pixelabnahme nach ADR-055 grün. Passagier-Minimalfluss BELASTBAR seit 2026-11-30, Modul insgesamt VORLÄUFIG |
| Brücke | 2026-11-05, `b16167c`; N2-Gegenstellenabgleich auf `a95e47d` | D1 ergänzt; P1–P4 am Hauptprozess durch N2 korrigiert. Rust-Brückencode unverändert; N5-Portannahme durch ADR-053 auf `c295ebb` korrigiert und nachgeprüft |
| Plattform | 2026-11-05, N2 auf `a95e47d`; N5 auf `c295ebb` | P1–P4 nach ADR-052 korrigiert; [Nachweise](research/q.10-n2-umsetzung.md), unabhängige Sicherheitsnachprüfung und volle CI grün. [N5](research/q.10-n5-umsetzung.md): Portannahme nach ADR-053 korrigiert, unabhängige Prüfung und volle CI grün; native Fehlerfolgen nur statisch, keine neue Beförderung |
| Inhalte & Mods (Lader) | 2026-11-05, `b16167c` | D2/D3 niedrig, Q.10-N4; P4-Empfangsgrenzen durch N2 auf `a95e47d` korrigiert |
| Lokalisierung | 2026-11-05, `b16167c` | P4 an der Plattformgrenze durch N2 auf `a95e47d` korrigiert; D3 weiter in Q.10-N4 |
| Grafik-Pipeline | 2026-11-05, `b16167c` | im benannten statischen Umfang keine weitere Abweichung gefunden |

Weitere vorläufige Fachmodule werden bei ihrer Umsetzung und spätestens an der nächsten Phasengrenze abgeglichen; für die oben geprüften Bestandteile spätestens nach zwei Phasengrenzen oder bis 2027-05-05. Frühere bestandene Tests ersetzen diesen Abgleich nicht.

Abschlussabgleich 3.2 am 2026-11-05 auf `18176a6`: Personen, Welt & Bau, Wegfindung, Takt, Spielfeld und Oberfläche in beide Richtungen einschließlich Aufrufstellen geprüft; isolierte Fehlerprobe durch Astra bestanden. Grundlegende Zuständigkeit/Leserichtung ohne neue gefundene Abweichung, aber hoher Personen-Zustandsfehler und mittlere Queue-/Diagnose-/Lektionsbefunde sperren den Abschluss. [Umfang, Einzelbefunde und Nachweise](research/3.2-abschlussabgleich.md); keine neue Beförderung oder Rückstufung bestehender belastbarer Grundsatzentscheidungen durch diesen Bericht.

<!-- ANCHOR:tooling-inventar -->
## 10. Tooling-Inventar

Reifegrad-Skala `[ROH]` → `[GEHÄRTET]` → `[KRITISCH]`; Pflichten zu Headern, Plattformen, Exit-Codes, Wiederholbarkeit und Nachweisen nach `AGENTS.md`, „Skripte, Umgebungen und reaktive Entscheidungen“. Hilfsskripte sind Node-Skripte (`scripts/*.mjs`), damit sie auf allen drei Plattformen ohne Zusatzwerkzeuge laufen (`project-context.md` Abschnitt 3).

| Skript | Zweck | Reifegrad | Plattform-Matrix | Voraussetzungen | Idempotenz |
|---|---|---|---|---|---|
| `scripts/check-licenses.mjs` | prüft die Lizenzen aller npm-Pakete aus `package-lock.json` gegen die erlaubte Liste (`project-context.md` Abschnitt 6, ADR-019); CI-Job `ts-security` | ROH (seit 2026-10-13, Schritt 2.1; Unit-Tests `scripts/check-licenses.test.mjs`, erzwungener Fehlerfall in Tests belegt) | Linux, macOS, Windows | Node 26.11.1, `package-lock.json` v3 | ja, nur lesend |
| `scripts/gen-types.mjs` | erzeugt die TypeScript-Typen der Verträge aus den Rust-Typen (ts-rs, Feature `ts`) nach `app/src/generated/`, wendet die automatisch behebbaren ESLint-Stilregeln an und formatiert mit Prettier; mit `--check` Vergleich mit dem eingecheckten Stand (CI-Job `rust-lint`, ADR-022) | ROH (seit 2026-10-13, Schritt 2.2; Unit-Tests `scripts/gen-types.test.mjs`, Abweichung in Tests belegt) | Linux, macOS, Windows | Node 26.11.1, Rust 1.98.1 mit cargo, git, npm-Abhängigkeiten | ja, erzeugt den Ordner vollständig neu |
| `scripts/gen-schema.mjs` | erzeugt die JSON-Schema-Dateien der Datenpakete aus den Rust-Typen (schemars, Feature `schema`) nach `content/schema/` und formatiert mit Prettier; mit `--check` Vergleich mit dem eingecheckten Stand (CI-Job `rust-lint`, ADR-025) | ROH (seit 2026-10-18, Schritt 2.4; Unit-Tests `scripts/gen-schema.test.mjs`, Abweichung in Tests und durch erzwungenen Fehler in der CI belegt) | Linux, macOS, Windows | Node 26.11.1, Rust 1.98.1 mit cargo, git, npm-Abhängigkeiten | ja, erzeugt den Ordner vollständig neu |
| `scripts/assets.mjs` | prüft die SVG-Quellen gegen den Stilleitfaden (Elemente, Attribute, Palette, Strichstärken, Größe gegen die Grundfläche) und die Zuordnung Objekt ↔ Grafik des Basispakets (Schritt 2.10); im CI-Job `ts-test` über `scripts/assets.test.mjs` | ROH (seit 2026-10-19, Schritt 2.10; Unit-Tests mit erzwungenen Verstößen) | Linux, macOS, Windows | Node 26.11.1 | ja, nur lesend |
| `tools/assets` (Rust-Werkzeug-Crate, `npm run build:assets`) | rastert SVG-Quellen zu Atlanten, Bildliste und Programmsymbol (ADR-033); in jedem `npm run build`, damit im Rauchtest und in den Release-Paketen auf drei Plattformen | ROH (seit 2026-10-19, Schritt 2.10; 7 cargo-Tests, darunter abgelehnte Quellen und gleiche Bytes bei Wiederholung) | Linux, macOS, Windows | Rust 1.98.1 mit cargo | ja, löscht die Atlasseiten und schreibt alles neu; gleiche Quellen ergeben dieselben Dateien |
| `scripts/bench-report.mjs` | schreibt das Ergebnis des Kern-Benchmarks als Tabelle mit Vergleich zum letzten Lauf auf `main` in die Job-Zusammenfassung (CI-Job `rust-bench`, ADR-022); nennt seit Q.6 das Prozessormodell und warnt bei einem anderen als auf `main` | ROH (seit 2026-10-13, Schritt 2.2; Unit-Tests `scripts/bench-report.test.mjs`) | Linux, macOS, Windows | Node 26.11.1 | ja, nur lesend |
| `scripts/ci-changes.mjs` | entscheidet im CI-Job „Änderungsart“, ob die Code-Jobs laufen: nicht bei reinen Doku-Änderungen auf einem Stand mit bestandenen Checks, sonst immer (ADR-043) | ROH (seit 2026-10-26, Schritt Q.5; Unit-Tests `scripts/ci-changes.test.mjs` mit erzwungenem Fehlerfall „Doku auf rotem Stand“) | Linux, macOS, Windows | Node 26.11.1, git mit voller Historie, `GH_TOKEN` mit `checks: read` | ja, nur lesend |
