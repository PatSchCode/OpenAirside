# Änderungsprotokoll

Noch keine veröffentlichte Version. Der Projektstand ist v0.0.0.

## Unveröffentlicht

### Neu

- Wände sind jetzt Glasfassaden und Böden Teppich, nach der Wahl des Projektinhabers aus den Grafik-Entwürfen (3.1b-N1). Sitzbank und Anlieferstelle behalten ihre Grafik; Objekt-IDs und Spielstände bleiben unverändert.
- Personenströme können nach Herkunft und aktuellem Ziel gefiltert und für dieselbe Etage vor und nach einem Umbau tabellarisch verglichen werden (3.3, ADR-060). Spielstände in Format 7 werden nach Format 8 migriert; die Herkunft vorhandener Personen bleibt unbekannt.
- Bevorzugte und zu meidende Wege lassen sich auf Boden markieren; Bauaufträge und ein eigenes Werkzeug zum Entfernen erhalten den Boden (3.3, ADR-059). Spielstandformat 7 weist ältere Spielstände ab.
- Das Terminalpanel hebt die Stationen mit der längsten aktuellen Wartezeit hervor (3.3, FR-058).
- Das Terminalpanel erklärt eine Sperre durch die land-/luftseitige Zonenregel (3.3, FR-043).
- Das Terminalpanel meldet eine fehlende Station in der verbleibenden Passagierroute (3.3, FR-043).
- Das Terminalpanel meldet auf Deutsch und Englisch, wenn der Zugang durch eine Personalzone den Weg zu einer Station blockiert (3.3, FR-043).
- Das Terminalpanel unterscheidet einen baulich unterbrochenen Fußweg von einer Zugangssperre (3.3, FR-043).

### Korrekturen

- Auf unmarkierten Wegen zum Terminalschalter können Passagiere einen kurzen Seitenweg nehmen. Vorhandene Bodenmarkierungen helfen ihnen, schneller am selben Eingang anzukommen (3.3).

- Das Spielfeld verlangt beim Start WebGL2 und zeigt bei fehlender Unterstützung eine lokalisierte Fehlermeldung (3.2, ADR-055).

- Sichtbare erste Terminallektion in Deutsch/Englisch: Start, Pause/Fortsetzen, reale Rückstaudiagnose, bestätigte schnellere Kontrolle und Abschluss bei vollständigen 40/40-Reisen. Fertige Passagiere verschwinden lokal nachgewiesen aus der Darstellung; gespeicherter Bestand bleibt erhalten (3.2 C3, ADR-054 und ADR-055; Linux-E2E mit SwiftShader bestanden).
- Terminalfluss mit tatsächlichen Warte-/Bedienplätzen, Eintritts-FIFO, Bedienzeit und vollständiger Vorstau-/Blockierdiagnose nachgebessert (3.2 C1/C2, ADR-054). Nicht kompatibel: Weltformat 6 weist Format 5 mit `migrationFailed` ab; Port 3 ersetzt Durchsatz durch `serviceTicks`, S-1-Layout bleibt 2.
- Ein Stationswechsel verwendet den alten Ankunftszustand nicht mehr für das neue Ziel; abgeschlossene Passagiere bleiben stehen (3.2, A1-Zwischenkorrektur unter ADR-054). Die weiteren Passagierfunktionen folgen im Fahrplan.
- Die Kern-Host-Verbindung wird nur durch eine ausdrückliche gültige Portübergabe ersetzt; unbekannte oder ungültige Nachrichten mit angehängten Ports erhalten die bestehende Verbindung (Q.10-N5, ADR-053).
- Unbekannte Kernnachrichten lassen den Kern weiter nutzbar; fehlerhafte Antworten werden nur ihrer tatsächlichen Anfrage zugeordnet und passende Anfragen sofort abgelehnt (Q.10-N2, ADR-052).
- Bestehende Sprach-Einzellimits werden auch im Hauptprozess geprüft; gültige Unicode-Namen und -Texte bleiben erhalten.

- Passagier-FIFO nach Speichern/Laden deterministisch fortsetzen und bei Nummernüberlauf die Bedienreihenfolge erhalten (Q.10-N3, ADR-051).
- Ungültige gespeicherte Passagierzustände und mehrdeutige Stations-/Queue-Zuordnungen vor Übernahme abweisen (Q.10-N3: damals Format 5; durch ADR-054 fortgeschrieben).

### Dokumentation

- Codex-Arbeitsregeln gezielt nach Dev-Templates ergänzt (Q.10, ADR-050).
- Ersten unabhängigen Architektur-Code-Abgleich mit offenen Befunden und
  Folgeschritten dokumentiert; keine neue Spielfunktion oder Abnahme behauptet.
- Dokumentarchive, Verweise und Register bewusster Umgebungsunterschiede gepflegt.
