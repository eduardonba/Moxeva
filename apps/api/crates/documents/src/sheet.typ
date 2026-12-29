// Modelo da folha. Os textos chegam em `data` e são sempre conteúdo, nunca código.
#let sheet = json(sys.inputs.data)
#let logo = sys.inputs.at("logo", default: none)

#let muted = luma(90)
#let line-color = luma(210)

// Mantém as quebras de linha que a pessoa digitou.
#let lines(value) = value.split("\n").map(line => [#line]).join(linebreak())

#set document(title: sheet.heading)
#set text(font: "Inter", size: 10pt, lang: "pt", region: "BR", fallback: false)
#set page(
  paper: "a4",
  margin: 20mm,
  footer: context align(center, text(size: 8pt, fill: muted)[
    #sheet.heading · Página #counter(page).get().first() de #counter(page).final().first()
  ]),
)
#show heading: set text(size: 10pt, weight: "semibold")
#show heading.where(level: 1): set text(size: 16pt)

#if sheet.notice != none {
  block(width: 100%, below: 8mm, inset: 10pt, stroke: 0.75pt + muted, text(weight: "semibold", lines(sheet.notice)))
}

#grid(
  columns: (1fr, auto),
  column-gutter: 10mm,
  {
    if logo != none {
      context {
        let picture = image(logo, height: 20mm, alt: sheet.company.first(default: sheet.heading))
        block(below: 10pt, if measure(picture).width > 40mm {
          image(logo, width: 40mm, alt: sheet.company.first(default: sheet.heading))
        } else {
          picture
        })
      }
    }
    for (position, line) in sheet.company.enumerate() {
      if position == 0 {
        text(size: 12pt, weight: "semibold", lines(line))
      } else {
        linebreak()
        text(fill: muted, lines(line))
      }
    }
  },
  align(right, {
    text(weight: "medium", lines(sheet.heading))
    for line in sheet.facts {
      linebreak()
      text(fill: muted, lines(line))
    }
  }),
)

#v(6mm)
#block(below: 5mm, heading(level: 1, lines(sheet.title)))

#if sheet.customer.len() > 0 {
  block({
    text(fill: muted)[Para]
    for (position, line) in sheet.customer.enumerate() {
      linebreak()
      if position == 0 { text(weight: "medium", lines(line)) } else { text(fill: muted, lines(line)) }
    }
  })
}

#if sheet.intro != none { block(above: 6mm, lines(sheet.intro)) }

// Algarismos da mesma largura, só onde há colunas de números: eles alargam também os hífens.
#let figures(value) = text(number-width: "tabular", lines(value))

#let total-size(position) = if position == sheet.totals.len() - 1 { 12pt } else { 10pt }
#let total-weight(position) = if position == sheet.totals.len() - 1 { "semibold" } else { "regular" }
#let total-text(position, value) = text(
  size: total-size(position),
  weight: total-weight(position),
  figures(value),
)

#v(4mm)
#if sheet.items.len() > 0 {
  let discounted = sheet.items.any(item => item.discount != none)
  let columns = if discounted { 5 } else { 4 }
  let rule = (bottom: 0.5pt + line-color)

  // Com valores de muitos bilhões, as colunas de dinheiro tomariam o lugar do nome do item.
  let amounts = sheet.items.map(item => (item.unit_price, item.discount, item.total)).flatten()
  let long = amounts.any(value => value != none and value.len() > 18)
  let money(value) = if long { text(size: 8pt, figures(value)) } else { figures(value) }

  // Uma linha não se parte entre páginas, a não ser que não caiba em uma.
  let tall(item) = item.description != none and item.description.split("\n").len() > 40

  // A última coluna não tem largura. Nela, uma célula vazia junta o último item aos totais, para o
  // total nunca ficar sozinho numa página. Nas outras linhas, o total do item a ocupa também.
  let row(position, item) = {
    let last = position == sheet.items.len() - 1
    let cell = table.cell.with(breakable: tall(item), stroke: rule)
    (
      cell({
        text(weight: "medium", lines(item.name))
        if item.description != none {
          linebreak()
          text(size: 9pt, fill: muted, lines(item.description))
        }
      }),
      cell(figures(item.quantity)),
      cell(money(item.unit_price)),
      ..if discounted { (cell(if item.discount != none { money(item.discount) }),) },
      cell(colspan: if last { 1 } else { 2 }, money(item.total)),
      ..if last {
        (table.cell(rowspan: 1 + sheet.totals.len(), breakable: tall(item), inset: 0pt)[],)
      },
    )
  }

  table(
    columns: (1fr, 28mm, ..(auto,) * (columns - 2), 0pt),
    align: (left, left, ..(right,) * (columns - 1)),
    stroke: none,
    inset: (x: 5pt, y: 6pt),
    table.header(
      repeat: true,
      ..(
        [Item],
        [Quantidade],
        [Preço],
        ..if discounted { ([Desconto],) },
      ).map(label => table.cell(stroke: rule, text(fill: muted, label))),
      table.cell(colspan: 2, stroke: rule, text(fill: muted)[Total]),
    ),
    ..sheet.items.enumerate().map(((position, item)) => row(position, item)).flatten(),
    ..sheet
      .totals
      .enumerate()
      .map(((position, (label, value))) => (
        table.cell(colspan: columns - 1, align: right, total-text(position, label)),
        table.cell(align: right, total-text(position, value)),
      ))
      .flatten(),
  )
} else if sheet.totals.len() > 0 {
  align(right, table(
    columns: 2,
    align: right,
    stroke: none,
    inset: (x: 5pt, y: 6pt),
    ..sheet
      .totals
      .enumerate()
      .map(((position, (label, value))) => (total-text(position, label), total-text(position, value)))
      .flatten(),
  ))
}

#if sheet.closing != none {
  let (label, value) = sheet.closing
  v(4mm)
  heading(level: 2, lines(label))
  lines(value)
}
