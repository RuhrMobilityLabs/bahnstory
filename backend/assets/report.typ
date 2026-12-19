// bahnstory – Verspätungsbericht (original spec P0–P9).
// Data comes from `data.json`, prepared and formatted in backend/src/report/pdf.rs.

#let data = json("data.json")

#let ink = rgb("#151515")
#let muted = rgb("#5f5f66")
#let signal = rgb("#ff5a1f")
#let signal-text = rgb("#c63a05")
#let good = rgb("#3a3f9a")
#let soft = rgb("#efeee9")
#let rule = rgb("#e2e0da")

#set document(title: data.title, author: "bahnstory")
#set text(font: "Barlow", lang: "de", region: "DE", size: 9.5pt, fill: ink)
#set par(leading: 0.62em)
#set page(
  paper: "a4",
  margin: 18mm,
  footer: context {
    let n = counter(page).get().first()
    if n > 1 {
      set text(size: 8pt, fill: muted)
      [bahnstory · Verspätungsbericht #h(1fr) Seite #n von #counter(page).final().first()]
    }
  },
)
#show heading: set text(font: "Barlow Condensed", weight: 700)
#show heading.where(level: 1): it => block(above: 20pt, below: 10pt, text(size: 22pt, it))
#show heading.where(level: 2): it => block(above: 14pt, below: 7pt, text(size: 14pt, it))

// ---------------------------------------------------------------- helpers

#let data-table(header, rows, columns: none) = {
  let n = header.len()
  table(
    columns: if columns == none { (1fr,) + (auto,) * (n - 1) } else { columns },
    stroke: (x, y) => (bottom: if y == 0 { 0.8pt + ink } else { 0.4pt + rule }),
    inset: (x: 5pt, y: 3.6pt),
    align: (x, y) => if x == 0 { left } else { right },
    table.header(..header.map(h => text(weight: 600, size: 8.5pt, h))),
    ..rows.flatten().map(c => text(size: 8.8pt, c)),
  )
}

#let bars(d, title) = block(breakable: false, {
  let maxv = calc.max(d.planned, d.actual, 1)
  text(weight: 600, title)
  v(3pt)
  grid(
    columns: (10mm, 1fr, 24mm),
    row-gutter: 5pt,
    column-gutter: 6pt,
    align: horizon,
    text(size: 8.5pt)[Soll],
    rect(width: d.planned / maxv * 100%, height: 9pt, fill: ink, radius: 2pt),
    text(size: 8.5pt, d.planned_label),
    text(size: 8.5pt)[Ist],
    rect(width: d.actual / maxv * 100%, height: 9pt, fill: signal, radius: 2pt),
    text(size: 8.5pt, weight: 600, d.actual_label),
  )
})

#let month-chart(items) = {
  let maxv = calc.max(..items.map(i => i.value), 1)
  let height = 40mm
  grid(
    columns: (1fr,) * items.len(),
    column-gutter: 2pt,
    row-gutter: 3pt,
    align: bottom + center,
    ..items.map(i => rect(width: 100%, height: calc.max(i.value / maxv * height, 0.6pt), fill: signal)),
    ..items.enumerate().map(((n, i)) => {
      if calc.rem(items.len() - 1 - n, 3) == 0 { text(size: 6.5pt, fill: muted, i.label) } else { [] }
    }),
  )
}

#let compact(entries) = {
  set text(size: 7pt)
  columns(2, gutter: 6mm, for e in entries {
    block(breakable: false, below: 9pt, width: 100%, stack(
      spacing: 2.5pt,
      grid(
        columns: (1fr, auto),
        column-gutter: 4pt,
        text(weight: 600, e.date + " · " + e.route),
        text(weight: 600, fill: signal-text, e.tag),
      ),
      par(leading: 0.5em, e.text),
    ))
  })
}

// One problem story with all details (P8).
#let problem(e) = block(breakable: false, width: 100%, below: 16pt, {
  grid(
    columns: (1fr, auto),
    column-gutter: 6pt,
    text(weight: 700, size: 10pt, e.date + " · " + e.route),
    text(weight: 700, size: 10pt, fill: signal-text, e.tag),
  )
  v(-2pt)
  line(length: 100%, stroke: 0.8pt + ink)
  v(-2pt)
  set text(size: 8.3pt)
  let facts(pairs) = grid(
    columns: (27mm, 1fr),
    column-gutter: 5pt,
    row-gutter: 4pt,
    ..pairs.map(((label, value)) => (text(fill: muted, label), value)).flatten(),
  )
  let journey(title, lines) = if lines.len() > 0 {
    block(below: 4pt, text(weight: 600, title))
    list(marker: text(fill: signal)[›], spacing: 4pt, body-indent: 4pt, ..lines)
  }
  grid(columns: (1fr, 1fr), column-gutter: 6mm, facts(e.times), facts(e.outcome))
  if e.planned.len() > 0 or e.actual.len() > 0 {
    v(3pt)
    grid(
      columns: (1fr, 1fr),
      column-gutter: 6mm,
      journey([Verbindungen geplant], e.planned),
      journey([Verbindungen tatsächlich], e.actual),
    )
  }
  if e.comment.len() > 0 {
    v(3pt)
    block(width: 100%, inset: (left: 6pt, y: 2pt), stroke: (left: 1.5pt + signal), {
      set par(leading: 0.55em, spacing: 0.8em)
      for p in e.comment { par(p) }
    })
  }
  v(1pt)
  text(size: 7.5pt, fill: muted, e.entered)
})

#let note(content) = if content != "" { text(size: 8pt, fill: muted, content) }

// ---------------------------------------------------------------- P1 title page

#place(top + left, dx: -18mm, dy: -18mm, rect(width: 210mm, height: 64mm, fill: signal))
#place(top + left, dy: -2mm, grid(
  columns: (auto, 1fr),
  column-gutter: 12pt,
  align: horizon,
  image("logo.svg", width: 17mm, alt: "bahnstory Logo"),
  [
    #text(font: "Barlow Condensed", weight: 700, size: 30pt)[bahnstory] \
    #text(size: 12pt)[Geplant war das anders.]
  ],
))
#v(50mm)
#text(font: "Barlow Condensed", weight: 700, size: 36pt)[Verspätungsbericht]
#v(2pt)
#text(size: 13pt)[Zeitraum: #data.period]
#if data.filters != "" [ \ #text(size: 11pt, fill: muted, data.filters) ]
\
#text(size: 9pt, fill: muted)[Erstellt am #data.generated]

#v(10mm)
#if not data.empty and data.door.stories > 0 {
  bars(data.door, [Reisezeit Tür zu Tür im Schnitt (#data.door.stories Storys, #data.door.extra)])
  v(8mm)
}

#grid(
  columns: (1fr, 1fr, 1fr),
  gutter: 7pt,
  ..data.tiles.map(t => rect(width: 100%, inset: 9pt, radius: 6pt, fill: soft, stroke: none, {
    text(font: "Barlow Condensed", weight: 700, size: 19pt, t.value)
    linebreak()
    text(size: 8.5pt, fill: muted, t.label)
  })),
)

#v(1fr)
#rect(width: 100%, inset: 9pt, radius: 6pt, stroke: 0.6pt + rule, text(size: 8.5pt)[
  *Hinweis:* Alle Angaben wurden von Reisenden selbst berichtet und nicht überprüft. Sie sind keine
  repräsentative Erhebung, zeigen aber, wie Fahrten mit Bus und Bahn erlebt werden.
])

#pagebreak()

// ---------------------------------------------------------------- P2 introduction

= Einleitung

Zugausfälle, verspätete Verbindungen und verpasste Anschlüsse prägen den Alltag vieler Bahnreisender. Offizielle
Statistiken der Verkehrsunternehmen messen zwar einzelne Zugfahrten und definierte Pünktlichkeitsschwellen, sie bilden
jedoch nicht ab, wie stark Störungen den tatsächlichen Reiseverlauf von Tür zu Tür verändern. Auf bahnstory halten
Nutzerinnen und Nutzer daher problematische Bahnfahrten fest und stellen den geplanten Ablauf der tatsächlichen Reise
gegenüber. Neben der ursprünglich vorgesehenen Verbindung, den aufgetretenen Problemen und der tatsächlich genutzten
Route werden insbesondere die geplanten und tatsächlichen Start- und Zielzeiten erfasst. Daraus lässt sich die reale
Tür-zu-Tür-Reisezeit berechnen und sichtbar machen, wo im Alltag zusätzliche Zeit verloren geht – sei es durch
Wartezeiten am Startbahnhof, weil Reisende planmäßig losgegangen sind, durch verpasste Anschlüsse mit längeren
Umsteigezeiten oder durch notwendige Umwege auf Alternativverbindungen. Dieser PDF-Report bündelt alle gesammelten
Erfahrungsberichte sowie die darauf aufbauenden Statistiken und Diagramme, um die erlebten Reisezeiten transparent
darzustellen und die Perspektive der Fahrgäste nachvollziehbar abzubilden.

#for p in data.intro [#p #parbreak()]

== Aussagekraft

bahnstory ist ein privates Hobbyprojekt. Es soll einen Eindruck geben, wie viele Probleme es auf Bahnreisen gibt, und vielleicht einen
Datensatz für die Forschung aufbauen. Die Zahlen sind nicht repräsentativ: Wer hier schreibt, hatte meist Ärger und
fährt oft oder gern Bahn; reibungslose Fahrten fehlen fast ganz. Der Bericht zeigt daher, wie Störungen verlaufen, nicht
wie oft sie vorkommen. Die Angaben sind aus dem Gedächtnis berichtet und nicht überprüft; bei wenigen Storys pro Ort oder
Linie entscheidet der Zufall.

== So wird gerechnet

#set list(marker: text(fill: signal)[•], spacing: 5pt)
- *Verspätung* = tatsächliche Ankunft − geplante Ankunft am Ziel. Früheres Ankommen zählt als 0.
- *Tür zu Tür* = vom Losgehen bis zum Ankommen, wenn Reisende das angegeben haben; sonst die
  geplante und tatsächliche Fahrt der Hauptverbindung.
- *Nur Fahrt* = Summe der einzelnen Verbindungen ohne Fußwege und Wartezeiten (nur Storys mit Details).
- *Fußwege:* Ohne andere Angabe gilt der Weg zur ersten und von der letzten Haltestelle als Fußweg.
- *Ausfall/SEV:* Eine Verbindung fiel ganz oder teilweise aus, oder es fuhr Schienenersatzverkehr.
- *Orte:* Zusätze wie „Hbf“ werden zusammengefasst; eine Story zählt für Start und Ziel.
- *Linien:* nur Bus und Bahn, ohne Auto, Taxi, Rad und Fußwege.

#if data.empty [
  #v(8mm)
  #text(size: 12pt)[Für diese Auswahl gibt es keine Storys.]
] else [

// ---------------------------------------------------------------- P3 overview

= Statistik im Überblick

#grid(
  columns: (1fr, 1fr),
  column-gutter: 10mm,
  data-table(([Kennzahl], [Wert]), data.overview),
  {
    if data.ride.stories > 0 {
      bars(data.ride, [Nur Fahrt im Schnitt (#data.ride.stories Storys)])
      v(6mm)
    }
    if data.wait.stories > 0 {
      bars(data.wait, [Warten und Umsteigen im Schnitt (#data.wait.stories Storys)])
      v(6mm)
    }
    if data.refunds.len() > 0 {
      text(weight: 600)[Erstattung]
      v(2pt)
      data-table(([Status], [Storys], [Anteil]), data.refunds)
    }
  },
)

#grid(
  columns: (1fr, 1fr),
  column-gutter: 10mm,
  [== Was passiert ist
    #data-table(([Grund], [Storys], [Anteil]), data.reasons)],
  [== Wie es weiterging
    #data-table(([Alternative], [Storys], [Anteil]), data.alternatives)],
)

// ---------------------------------------------------------------- P4 months

#pagebreak(weak: true)
= Nach Monat

#if data.months_chart.len() > 0 [
  Verspätung gesamt pro Monat (Reisedatum)
  #v(4pt)
  #month-chart(data.months_chart)
  #v(6mm)
]

#data-table(([Monat], [Storys], [Verspätung], [Ø], [Ausfall/SEV], [Mehrkosten]), data.months_table)

// ---------------------------------------------------------------- P5 places

#pagebreak(weak: true)
= Nach Ort

Die #data.places.len() Orte mit der größten Gesamtverspätung (Start- und Zielorte).
#v(4pt)
#data-table(([Ort], [Storys], [Verspätung], [Ø], [Ausfall/SEV], [Mehrkosten]), data.places)

// ---------------------------------------------------------------- P6 lines and places

#pagebreak(weak: true)
= Auffällige Linien und Orte

== Linien mit der höchsten Ø Verspätung
#note([Berücksichtigt werden Linien mit mindestens #data.line_min Nennung#if data.line_min > 1 [en].])
#v(3pt)
#if data.lines_delay.len() > 0 {
  data-table(([Linie], [Storys], [Ø Verspätung], [Gesamt]), data.lines_delay)
} else [Keine Linienangaben.]

== Linien mit den meisten Ausfällen und SEV
#if data.lines_cancel.len() > 0 {
  data-table(([Linie], [Nennungen], [Ausgefallen], [SEV], [Quote], [Ø Verspätung]), data.lines_cancel)
} else [Keine Ausfälle mit Linienangabe.]

== Orte mit den meisten Ausfällen und SEV
#note[Gezählt am Startort.]
#v(3pt)
#if data.places_cancel.len() > 0 {
  data-table(([Ort], [Storys], [Ausfall/SEV], [davon SEV], [Quote]), data.places_cancel)
} else [Keine Ausfälle.]

// ---------------------------------------------------------------- P7 positive stories

#pagebreak(weak: true)
= Lichtblicke

#if data.positives.count == "0" [Für diese Auswahl gibt es keine Lichtblicke.] else [#data.positives.count Reisende haben etwas Gutes erlebt.]
#v(4pt)
#if data.positives.tags.len() > 0 {
  box(width: 60%, data-table(([Was war gut?], [Nennungen], [Anteil]), data.positives.tags))
}
#v(4mm)
#note(data.positives.note)
#v(2pt)
#compact(data.positives.entries)

// ---------------------------------------------------------------- P8 problem stories

#pagebreak(weak: true)
= Gemeldete Probleme

Alle Problem-Storys mit ihren Angaben und dem vollständigen Kommentar, nach Reisedatum sortiert (neueste zuerst).
#v(2pt)
#note(data.problems.note)
#v(4pt)
#for e in data.problems.entries { problem(e) }
]
