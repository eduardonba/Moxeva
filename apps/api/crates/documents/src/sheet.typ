// Modelo da folha. Os textos chegam em `data` e são sempre conteúdo, nunca código.
#let sheet = json(sys.inputs.data)

#set document(title: sheet.heading)
#set page(paper: "a4", margin: 20mm)
#set text(font: "Inter", size: 10pt, lang: "pt", region: "BR", fallback: false)

#text(size: 9pt, sheet.heading)

#text(size: 16pt, weight: "semibold", sheet.title)

#table(
  columns: (1fr, auto, auto, auto),
  align: (left, right, right, right),
  stroke: (x: none, y: 0.5pt + luma(210)),
  table.header(repeat: true, [Item], [Quantidade], [Preço], [Total]),
  ..sheet.items.map(item => (
    {
      text(weight: "medium", item.name)
      if item.description != none {
        linebreak()
        text(size: 9pt, item.description)
      }
    },
    item.quantity,
    item.unit_price,
    item.total,
  )).flatten(),
)

#align(right, table(
  columns: 2,
  align: (left, right),
  stroke: none,
  ..sheet.totals.flatten(),
))
