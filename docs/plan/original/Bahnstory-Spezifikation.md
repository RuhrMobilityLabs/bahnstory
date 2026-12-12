# Bahnstory – Spezifikation

## 1. Einleitung

- **Was:** Web-App, in der Reisende Geschichten von Verspätungen (Soll vs. Ist) und positive Erfahrungen („Lichtblicke“) teilen.
- **Ziel:** Probleme im Bahn- und ÖPNV-Alltag sichtbar und auswertbar machen; Auswertung als PDF-Bericht.
- **Plattform:** Mobile-first (Handy-Browser), Desktop voll nutzbar.
- **Sprache:** Deutsch.
- **Grundlage:** Prototyp (einzelne HTML-Seite, Daten nur im Browser). Die richtige Version braucht ein Backend mit gemeinsamer Datenbank.

### Begriffe

| Begriff | Bedeutung |
|---|---|
| Story | Ein Eintrag; Art `delay` (Verspätung) oder `good` (Lichtblick) |
| Soll / Ist | Geplante / tatsächliche Reise |
| Verbindung (Leg) | Teilstrecke mit Verkehrsmittel, Haltepunkten und Zeiten |
| Tür zu Tür | Losgehen zuhause bis Ankunft am Ziel |
| Nur Fahrt | Summe der Zeiten in Verkehrsmitteln |
| SEV | Schienenersatzverkehr |

---

## 2. Features

### F1 Verspätungs-Story erfassen

- **F1.1** Kopfdaten: Start-Ort, Ziel-Ort, Reisedatum.
- **F1.2** Soll: Startzeit (los zuhause), Ankunftszeit (am Ziel), 1..n Verbindungen.
- **F1.3** Verbindung: Typ, Bezeichnung (z. B. „RE 7“), Von-Haltepunkt + Abfahrt, Nach-Haltepunkt + Ankunft.
- **F1.4** Typen:
  - Zug: Fernzug (ICE/IC), Regionalzug (RE/RB), S-Bahn
  - Nahverkehr: ÖPNV (Bus, Tram, U-Bahn), SEV/Ersatzbus
  - Individuell: Auto, Taxi/Uber, Fahrrad/Scooter
- **F1.5** Ist: gleiche Felder wie Soll; Button „Soll-Daten übernehmen“ zum Kopieren.
- **F1.6** Status je Soll-Verbindung: Pünktlich, Verspätet, Ausgefallen, Durch SEV ersetzt (optional).
- **F1.7** Abschluss: Mehrkosten (EUR), Erstattung (Ja / Nein / Beantragt), Kommentar.
- **F1.8** Hinweis: Ohne andere Angabe gilt der Weg zum ersten bzw. vom letzten Haltepunkt als Fußweg; sonst als eigene Verbindung erfassen.
- **F1.9** Komfort:
  - Nach-Haltepunkt einer Verbindung wird als Von-Haltepunkt der nächsten vorbelegt.
  - Neue Verbindung übernimmt Typ, Haltepunkt und Zeit der vorigen.
  - Entwurf wird automatisch zwischengespeichert.
- **F1.10** Pflicht: Start, Ziel, Soll-Ankunft (oder letzte Soll-Ankunftszeit), Ist-Ankunft.

### F2 Lichtblick erfassen

- **F2.1** Felder: Start, Ziel, Datum, Typ, Bezeichnung (optional).
- **F2.2** „Was war gut?“ (Mehrfachauswahl): Pünktlich angekommen, Nettes Personal, Hilfsbereite Mitreisende, Anschluss hat geklappt, Gute Information, Sauber & bequem, Schöne Strecke, Sonstiges.
- **F2.3** Freitext „Deine Geschichte“.
- **F2.4** Pflicht: Start, Ziel und (mind. 1 Punkt aus F2.2 oder Text).

### F3 Berechnungen (automatisch, live)

- **F3.1** Soll Tür zu Tür = Soll-Ankunft − Soll-Start.
- **F3.2** Soll nur Fahrt = Σ (Ankunft − Abfahrt) der Soll-Verbindungen.
- **F3.3** Ist Tür zu Tür, Ist nur Fahrt: analog.
- **F3.4** Soll-Start → Ist-Ankunft.
- **F3.5** Verspätung = Ist-Ankunft − Soll-Ankunft.
- **F3.6** Fehlt Start/Ankunft, gilt erste Abfahrt / letzte Ankunft.
- **F3.7** Mitternacht: Zeit kleiner als vorherige ⇒ +24 h. Ist-Start wird dem Soll-Start auf ±12 h zugeordnet.

### F4 Orts-Vorschläge

- **F4.1** Autovervollständigung für Städte (Start/Ziel) und Haltepunkte (zusätzlich „Stadt Hbf“).
- **F4.2** Treffer am Wortanfang zuerst, dann enthaltene; max. 7; Tastatur (↑/↓/Enter/Esc).
- **F4.3** Freitext immer erlaubt.
- **F4.4** Echte Version: Haltestellen-Datenbank statt fester Liste (z. B. offene Haltestellendaten).

### F5 Übersicht & Suche

- **F5.1** Liste aller Storys, neueste zuerst.
- **F5.2** Filter: Alle / Verspätungen / Lichtblicke (mit Anzahl).
- **F5.3** Volltextsuche: Orte, Linien, Kommentar/Text, Lichtblick-Kategorien.

### F6 Kennzahlen Startseite (nur Verspätungs-Storys)

- **F6.1** Anzahl Verspätungen, Ø Verspätung, Summe Mehrkosten, Anzahl Lichtblicke.
- **F6.2** Ø Reisezeit Tür zu Tür Soll vs. Ist (Balken) + Ø reine Fahrzeit + Mehraufwand in %.
- **F6.3** Rekorde aktueller Monat:
  - Verbindung mit größter Verspätung (markierte Problem-Verbindung, sonst längste Zug-/ÖPNV-Strecke)
  - Stadt mit den meisten Verspätungsminuten (Start/Ziel)

### F7 Detail, Bearbeiten, Löschen

- **F7.1** Detailansicht je Story-Art.
- **F7.2** Bearbeiten im jeweiligen Formular.
- **F7.3** Löschen mit Bestätigung im Seiteninhalt (kein Browser-Dialog).

### F8 PDF-Export

- Siehe Abschnitt 4.

### F9 Neu für die richtige Version

- **F9.1** Backend + Datenbank; Storys für alle sichtbar.
- **F9.2** Konten (optional anonym posten); nur Autor darf bearbeiten/löschen.
- **F9.3** Moderation: Melden, Ausblenden, Spam-Schutz.
- **F9.4** Datenschutz: keine personenbezogenen Daten im öffentlichen Feed; DSGVO-Hinweise.
- **F9.5** Paginierung/Lazy Loading (Tausende Einträge).
- **F9.6** PDF-Bericht serverseitig, optional mit Filter (Zeitraum, Stadt, Linie).

### Datenmodell (Kurzfassung)

```
Story
  id, kind: "delay" | "good", createdAt, authorId
  from, to, date (YYYY-MM-DD)

  // kind = delay
  soll: Section, ist: Section
  cost: number (EUR), refund: "ja" | "nein" | "offen"
  comment: string

  // kind = good
  type, line, tags: GoodTag[], text

Section
  start: "HH:MM", arrive: "HH:MM", legs: Leg[]

Leg
  type, line, from, dep: "HH:MM", to, arr: "HH:MM"
  status?: "ok" | "late" | "cancel" | "sev"   // nur Soll
```

---

## 3. Design (Pages/Screens)

### Gestaltung

- **Idee:** Anzeigetafel trifft Fahrkarte; Soll/Ist als zwei übereinanderliegende Zeitbalken.
- **Farben:** Hell/Dunkel-Modus.

  | Rolle | Farbe |
  |---|---|
  | Grund | Off-White `#f6f5f2` / `#121316` |
  | Schrift | `#151515` |
  | Verspätung (Akzent) | Signal-Orange `#ff5a1f` |
  | Lichtblicke | Indigo `#3a3f9a` |
  | Sonne | Gelb `#f2b705` |

- **Typ-Farben:**

  | Typ | Farbe |
  |---|---|
  | Fernzug | Rot `#d23434` |
  | Regio | Bordeaux `#a8325f` |
  | S-Bahn | Grün `#1f8a55` |
  | ÖPNV | Blau `#2c6bc4` |
  | SEV | Gelb `#e09a00` |
  | Auto | Grau `#6d6f78` |
  | Taxi | Schwarz `#2b2b2b` |
  | Rad | Violett `#7d55e0` |

- **Schrift:** Barlow Condensed (Titel, Zahlen), Barlow (Text).
- **Layout:** eine Spalte, max. 760 px; ab 700 px zwei Spalten bei Kacheln/Panels.
- **Bedienung:** Ziele ≥ 44 px, Eingaben 16 px (kein iOS-Zoom), sichtbarer Fokus, reduzierte Bewegung respektieren.

### Globale Elemente

- **G1** Kopfleiste (sticky): Logo „Bahnstory“; Desktop: Button „+ Neue Story“.
- **G2** Mobil: runder „+“-Button unten rechts.

### Screens

| ID | Route | Screen | Inhalt |
|---|---|---|---|
| S1 | `/` | Startseite | Titel „Geplant war das anders.“, Beschreibung, Kennzahlen (F6), Buttons „Lichtblick teilen“ + „PDF-Bericht exportieren“, Suche, Filter, Story-Liste |
| S2 | `/neu` | Auswahl | Zwei große Karten: „Verspätung melden“ / „Lichtblick teilen“ |
| S3 | `/verspaetung` | Verspätung erfassen | 3 Schritte (Soll · Ist · Abschluss), sticky Schrittleiste, Live-Leiste (Soll/Ist-Zeiten, Verspätung) |
| S3.1 | – | Schritt Soll | Start, Ziel, Datum, Start-/Ankunftszeit, Fußweg-Hinweis, Verbindungskarten (farbiger Rand nach Typ), „+ Verbindung“ |
| S3.2 | – | Schritt Ist | Status je Soll-Verbindung (4er-Auswahl), „Soll-Daten übernehmen“, Felder wie Soll |
| S3.3 | – | Schritt Abschluss | Berechnete Zeiten (F3) + Zeitbalken, Mehrkosten, Erstattung, Kommentar, „Story speichern“ |
| S4 | `/lichtblick` | Lichtblick erfassen | Sonne + Titel, Start/Ziel/Datum, Typ/Linie, Auswahl-Chips, Text, „Lichtblick speichern“ |
| S5 | `/story/:id` | Detail Verspätung | Strecke, große Verspätungszahl, Zeitbalken + Legende, Zeiten-Kacheln, Soll-/Ist-Verbindungen mit Status, Kosten/Erstattung/Kommentar, Bearbeiten/Löschen |
| S6 | `/story/:id` | Detail Lichtblick | Indigo-Karte mit Sonne, Strecke, Typ/Linie, Chips, Text, Bearbeiten/Löschen |
| S7 | `/story/:id/bearbeiten` | Bearbeiten | S3 bzw. S4, vorbefüllt |

### Komponenten

| ID | Komponente | Beschreibung |
|---|---|---|
| C1 | Verspätungskarte | Strecke, Datum, Soll-/Ist-Zeiten, Badge Ausfall/SEV, rechts „+X Min.“ hinter gestrichelter Trennlinie (Fahrkartenabriss), Mini-Zeitbalken, 2 Zeilen Kommentar |
| C2 | Lichtblick-Karte | Indigo getönt, Sonne statt Zahl, Kategorie-Chips, 3 Zeilen Text |
| C3 | Zeitbalken | Zeilen Soll/Ist; Segmente je Verbindung in Typ-Farbe; Strich = Ankunft (Ist orange) |
| C4 | Kennzahl-Kachel | Große Zahl + Label |
| C5 | Autovervollständigung | Dropdown unter Feld, Treffer hervorgehoben |
| C6 | Status-Badges | Pünktlich (grün), Verspätet (orange), Ausgefallen (rot), SEV (gelb); Erstattung Ja/Nein/Beantragt |

---

## 4. PDF-Report

- **P0 Format:** A4 hoch, Ränder 18 mm; Fußzeile ab Seite 2: „Bahnstory · Verspätungsbericht · Seite x von y“.
- **P0.1 Umfang:** Alle Verspätungs-Statistiken nur aus `kind = delay`; Lichtblicke separat.
- **P0.2 Skalierung:** Tabellen begrenzt (Top-N), Kommentare kompakt – auch bei Tausenden Einträgen lesbar.

### P1 Titelblatt

- Orangefarbenes Kopfband, Logo, „Bahnstory“, „Verspätungsbericht“, Zeitraum, Erstellungsdatum.
- Grafik Soll- vs. Ist-Balken.
- 6 Kacheln:
  - Verspätungs-Storys
  - Gesamtverspätung
  - Mehrkosten
  - Ø Verspätung
  - Anteil mit Ausfall/SEV
  - davon erstattet
- Hinweis: selbst berichtete, ungeprüfte Daten.

### P2 Einleitung

- Was Bahnstory ist; Kernzahlen in Sätzen (inkl. Anzahl Lichtblicke).
- „So wird gerechnet“: Verspätung (frühere Ankunft = 0), Tür zu Tür, Nur Fahrt, Fußwege, Ausfall/SEV, Städte (Hbf-Zusätze zusammengefasst), Linien (ohne Auto/Taxi/Rad).

### P3 Statistik im Überblick (Tabelle)

- Storys, Gesamtverspätung, Ø, Median, Maximum.
- Storys mit Ausfall/SEV (Anzahl, %).
- Mehrkosten gesamt / erstattet / beantragt / nicht erstattet.
- Anzahl Lichtblicke.

### P4 Nach Monat

- Balkendiagramm Gesamtverspätung (letzte 24 Monate).
- Tabelle (neueste zuerst): Monat, Storys, Verspätung gesamt, Ø, Ausfall/SEV, Mehrkosten.

### P5 Nach Stadt

- Top 25 Start-/Zielorte nach Gesamtverspätung.
- Spalten: Stadt, Storys, Verspätung gesamt, Ø, Ausfall/SEV, Mehrkosten.

### P6 Auffällige Linien und Städte

- **P6.1** Linien mit höchster Ø Verspätung (Top 15). Mindestzahl an Nennungen je Linie:

  | Storys gesamt | Mindestnennungen |
  |---|---|
  | unter 50 | 1 |
  | ab 50 | 3 |
  | ab 200 | 5 |

- **P6.2** Linien mit den meisten Ausfällen/SEV (Top 15): Nennungen, ausgefallen, SEV, Quote, Ø Verspätung.
- **P6.3** Städte mit den meisten Ausfällen/SEV (Top 15), gezählt am Abfahrtsort.

### P7 Lichtblicke

- Anzahl, Tabelle Kategorien (Nennungen, Anteil).
- Geschichten im Kompaktformat (P9).

### P8 Kommentare

- Alle Kommentare zu Verspätungen, neueste zuerst, Kompaktformat (P9).

### P9 Kompaktformat (Kommentare/Lichtblicke)

- 2 Spalten, 7 pt.
- Kopfzeile: Datum, Start > Ziel, rechts Tag (z. B. „+46 min · SEV“ bzw. erste Kategorie „+n“).
- Text max. 180 Zeichen, an Wortgrenze gekürzt.

### P10 Technik

- Prototyp: jsPDF im Browser; Standardschrift ohne „€“ und „→“ (ersetzt durch „EUR“, „>“).
- Echte Version:
  - Erzeugung serverseitig (große Datenmengen)
  - eingebettete Schrift mit vollem Zeichensatz
  - optionale Filter (F9.6)
