# ADR-0014 — Licença proprietária com código visível (portfólio)

- **Status:** aceita (2026-12-21)
- **Resolve:** decisão em aberto D17

## Contexto
O repositório será público no GitHub para servir de portfólio: recrutadores e entrevistadores precisam conseguir ler o código e, se quiserem, rodá-lo localmente. O autor não quer que terceiros usem o projeto comercialmente nem o reaproveitem em outros produtos.

Licenças open source (MIT, Apache-2.0, GPL, AGPL) não servem: todas permitem uso comercial por terceiros. Licenças de conteúdo como CC BY-NC não foram feitas para software.

## Decisão
- Licença **proprietária, "todos os direitos reservados"**, no arquivo `LICENSE` da raiz, em português com resumo em inglês.
- Permitido sem pedir: ler o código e executá-lo localmente apenas para avaliar o trabalho do autor.
- Proibido sem autorização escrita: uso comercial, cópia, modificação, redistribuição e uso em produção.
- Metadados alinhados: `license = "LicenseRef-Proprietary"` e `publish = false` no `Cargo.toml`, `"license": "UNLICENSED"` e `"private": true` nos `package.json`, e a mesma informação no campo `license` do OpenAPI.

## Consequências
- O GitHub mostra o repositório sem licença reconhecida (o que é correto: não é open source).
- Pelos Termos de Serviço do GitHub, qualquer pessoa ainda pode visualizar e criar forks dentro da plataforma; a licença não impede isso, mas não concede nenhum outro direito.
- Contribuições externas não são esperadas; não haverá `CONTRIBUTING.md` aberto a terceiros enquanto essa licença valer.
- Se o produto um dia for vendido ou aberto, basta uma nova ADR trocando a licença: o autor é o único titular dos direitos.
- Não é aconselhamento jurídico. Para uso comercial real, revisar com um advogado.
