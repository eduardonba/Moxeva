# Etapa 5, bloco 4 — PDF, logo e painel: plano de implementação

> **Situação:** escrito em 2026-12-26 e **aprovado em 2026-12-29**, com as bibliotecas novas, as seis decisões do fim e dois ajustes feitos na revisão: a formatação do crate novo e a política do `cargo deny`. As regras do banco e as consultas do painel foram ensaiadas e desfeitas ([resultados](#ensaio-no-banco)).
>
**Objetivo:** entregar orçamentos e propostas em PDF com a logo da empresa, e trocar o Início vazio por um painel com números reais.

**Arquitetura:** o gerador de PDF fica num crate próprio, `documents`, que recebe dados e devolve bytes, sem conhecer banco nem HTTP. A API lê, fecha a transação, gera e só então responde. A logo fica no banco, com o mesmo isolamento do resto. O painel é um módulo só de leitura, `dashboard`, com três consultas numa mesma fotografia do banco.

**Stack:** a do bloco 3, mais as bibliotecas da [próxima seção](#bibliotecas-novas-aprovadas).

**Especificação:** [etapa-5-modulos-comerciais.md](../specs/etapa-5-modulos-comerciais.md), seções 4.5 a 4.7, 5, 6, 8, 9, 10, 11, 12, 13 (**bloco 4**), 14 e 15. ADRs: 0001, 0007, 0018 e 0019.

**Depende de:** bloco 3 na `main` (PR 5).

## Bibliotecas novas, aprovadas

| Pacote                        | Versão                | Para quê                                           | Observação                                                                                        |
| ----------------------------- | --------------------- | -------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| `typst`, `typst-pdf`          | `=0.15.1`             | PDF                                                | Já previstos na especificação. Licença Apache-2.0, Rust 1.92 ou mais novo (o projeto usa 1.100.1) |
| `typst-layout`                | `=0.15.1`             | O tipo `PagedDocument`, que nesta versão mora nele | **Não estava na especificação.** Já vem junto com `typst`: não baixa nada a mais                  |
| `comemo`                      | `0.5.1`               | Esvaziar a memória do Typst depois de cada PDF     | **Não estava na especificação.** Também já vem junto                                              |
| `image`                       | `0.25`, só PNG e JPEG | Conferir e regravar a logo                         | Já prevista. O Typst usa a mesma                                                                  |
| Inter, em quatro arquivos TTF | 4.1                   | Letra do PDF                                       | Já prevista. Licença OFL, com o texto da licença ao lado                                          |

No site, nada novo: o LayerChart já está instalado.

## Onde cada parte pode ser feita

| Tarefa                             | Nuvem              | Computador de desenvolvimento                                                                |
| ---------------------------------- | ------------------ | --------------------------------------------------------------------------------- |
| 1. Medir o Typst                   | Só como referência | **Precisa ser nele.** A especificação pede a medida na máquina de desenvolvimento |
| 2 a 9                              | Sim                | Sim                                                                               |
| 10. Conferir no celular e imprimir | Não                | **Sim**                                                                           |

## Restrições globais

- Valem as dos planos dos blocos [1](etapa-5-bloco-1-plano.md#restrições-globais), [2](etapa-5-bloco-2-plano.md#restrições-globais) e [3](etapa-5-bloco-3-plano.md#restrições-globais).
- **Parar e perguntar** se, na Tarefa 1, recompilar a API depois de uma mudança comum ficar **mais de 30 s** mais lento, ou se um PDF de 200 itens passar de **3 s** na versão final.
- O que a pessoa digita entra no Typst só como **dado**. O modelo não usa `eval`, e o gerador não alcança disco, rede nem pacotes.
- No máximo **2** PDFs ao mesmo tempo e espera de até **5 s**, depois 503. A vaga só volta quando a geração termina de fato.
- Limites: PDF, **20 em 1 min** por pessoa e **10 em 1 min** por IP no link; logo, **10 em 1 h** por empresa.
- Logo: PNG ou JPEG de até **1 MB** (1.048.576 bytes) e **4.000 × 4.000**; regravada em PNG de até **512** pixels de lado e **1,5 MB**.
- Nomes de arquivo fixos: `orcamento-12.pdf` e `proposta-12.pdf`. Nas versões seguintes, `proposta-12-v2.pdf`.
- Painel em até **100 ms** no banco com 20 mil orçamentos. `/p/[token]` abaixo de **100 KB** de JavaScript inicial (hoje, 78,5 KB). O gráfico só carrega quando aparece.
- CPF do cliente nunca inteiro, também nos PDFs. Nenhum PDF ou logo por link vencido, trocado, cancelado ou inventado.
- WCAG 2.2 AA nos dois temas, a partir de 375 px. O painel mostra os números sem JavaScript; só o desenho do gráfico precisa dele.

## Foco da revisão

Cinco situações que machucam quem usa e que um teste comum deixaria passar:

1. **Emoji ou letra que a Inter não tem no título.** O PDF não pode falhar nem sair com quadrados no meio do texto. Emojis somem; outros caracteres sem desenho viram "?". Tarefa 2.
2. **Uma palavra enorme sem espaço** (um endereço de site na descrição). O Typst não quebra palavras, e ela invadiria a coluna do preço. Tarefa 2.
3. **Foto da logo tirada no celular.** O JPEG vem deitado, com a rotação escrita nos metadados. Ao descartar os metadados sem girar antes, a logo ficaria de lado em todas as propostas. Tarefa 3.
4. **Alguém baixa o PDF de uma proposta cancelada ou vencida e o repassa.** O papel não pode parecer uma proposta que ainda vale. Tarefa 5.
5. **O painel e o gráfico discordam**, ou uma proposta aprovada às 22h conta no dia seguinte. Os cartões são a soma dos pontos do gráfico, e o dia é o de São Paulo. Tarefa 6.

## Diferenças em relação à especificação

**Não funcionaria como está escrito**

- **Os testes do crate novo não rodariam.** Com um workspace, `cargo test` e `cargo clippy` na raiz só olham a API, e `cargo fmt` também. Entram `--workspace` nos dois primeiros e `--all` na formatação, no `ci.yml` e no `api.ps1`. Se errado: um teste do PDF quebraria sem ninguém ver.
- **O servidor do site recusaria a logo de 1 MB**, porque o limite, já ajustado para `1M` no bloco 2, conta também a embalagem do formulário. Passa a `2M` no Compose e nos testes. A API continua em 1 MB. Se errado: um número.
- **O Typst guarda na memória os documentos já gerados**, com dados de clientes, até alguém mandar esvaziar. Depois de cada PDF, `comemo::evict(0)`. Se errado: a memória cresce, e aparece na medição da Tarefa 9.

**Decisões que a especificação deixa em aberto**

- **O formato PDF/UA (acessível) não é exigido ao gerar**, porque uma única letra sem desenho derrubaria o PDF inteiro. O arquivo já sai com as marcações de acessibilidade, e um teste prova que o modelo passa na norma. Se errado: uma linha.
- **A logo viaja como corpo binário do `PUT`**, sem formulário entre o site e a API. Evita mais uma biblioteca. Se errado: a rota ganha outro formato.
- **Orçamento sem itens também tem PDF**, com total zero, mas a tela não oferece o botão. Se errado: uma condição.
- **A auditoria do PDF é gravada depois de ele ficar pronto e antes de sair.** Se ela falhar, o PDF não é entregue. Um 503 não vira registro. Se errado: a ordem de duas chamadas.
- **Baixar o PDF pelo link não vira evento** no histórico da proposta. A especificação só lista a visualização. Se errado: um tipo de evento a mais, com migration.
- **Semanas começam na segunda, e em 90 dias a primeira e a última podem ser parciais.** Assim a soma do gráfico é igual à dos cartões. "12 meses" são o mês atual e os 11 anteriores, desde o dia 1º. Se errado: o primeiro dia de cada período.
- **"Empresa nova" é a que nunca teve orçamento.** Se errado: uma condição.

---

## Ensaio no banco

Feito em 2026-12-26, no PostgreSQL 18.7 da nuvem, e desfeito.

**Regras da logo.** Com o link de uma proposta aprovada, a logo aparece. Com o de uma vencida, com um inventado e sem contexto, não. Pelo link, alterar e excluir não atingem nenhuma linha.

**Definições do painel.** Oito orçamentos com situações escolhidas, em 30 dias:

| Orçamento | Versões                                        | Na taxa                       | No gráfico                |
| --------- | ---------------------------------------------- | ----------------------------- | ------------------------- |
| 1         | Vencida (100), depois aprovada (120)           | 1 aprovado de 1               | Enviado 120; aprovado 120 |
| 2         | Recusada (200), depois enviada em aberto (210) | Não conta                     | Enviado 210               |
| 3         | Venceu sem ninguém gravar (300)                | Vencido, no dia em que venceu | Enviado 300               |
| 4         | Enviada e cancelada (400)                      | Não conta                     | Enviado 400               |
| 5         | Recusada (500), depois cancelada (510)         | Não conta                     | Enviado 510               |
| 6         | Aprovada há 40 dias (600)                      | Fora do período               | Nada                      |
| 7         | Aprovada hoje (700)                            | 1 aprovado de 1               | Enviado 700; aprovado 700 |
| 8         | Sem proposta                                   | Não conta                     | Nada                      |

Resultado: em aberto, 1 (210); aprovadas, 2 (820); taxa, 2 ÷ 3 = 67%. Todos como a seção 4.7 define.

**Tempo**, com 20 mil orçamentos, 40 mil propostas e 10 mil clientes, somando as três consultas:

| Período  | Primeira versão das consultas | Versão deste plano |
| -------- | ----------------------------: | -----------------: |
| 30 dias  |                  112 a 123 ms |         50 a 60 ms |
| 90 dias  |                        156 ms |         55 a 80 ms |
| 12 meses |                        138 ms |        65 a 105 ms |

Em 12 meses, uma das medidas passou um pouco da meta. O que mais pesava era refazer a conta de datas em cada linha: por isso a API calcula o primeiro dia **antes** e o envia pronto. Um índice com todos os campos do painel não ajudou e **não entra**.

## A migration

`database/migrations/20261227000001_logos.up.sql`, ensaiada como está:

```sql
-- Logo da empresa e índices do painel (especificação da Etapa 5, seções 4.7, 6 e 8).

CREATE TABLE tenant_logos (
  tenant_id uuid PRIMARY KEY REFERENCES tenants ON DELETE CASCADE,
  -- Sempre um PNG feito pela API, nunca o arquivo recebido.
  image bytea NOT NULL CHECK (octet_length(image) BETWEEN 1 AND 1572864),
  updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TRIGGER tenant_logos_updated_at BEFORE UPDATE ON tenant_logos
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE tenant_logos ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_logos FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_logos_active ON tenant_logos TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
-- Quem tem o link vê a logo no documento, enquanto pode ver o documento.
CREATE POLICY tenant_logos_by_link ON tenant_logos FOR SELECT TO app_user
  USING (EXISTS (
    SELECT 1 FROM proposals p
    WHERE p.tenant_id = tenant_logos.tenant_id
      AND p.link_hash = (SELECT app_current_token_hash())
      AND proposal_state(p.status, p.valid_until, p.first_viewed_at) <> 'expired'));

GRANT SELECT, INSERT, DELETE, UPDATE (image) ON tenant_logos TO app_user;

CREATE INDEX budgets_created_idx ON budgets (tenant_id, created_at DESC);
CREATE INDEX proposal_events_recent_idx ON proposal_events (tenant_id, created_at DESC)
  WHERE type IN ('sent', 'viewed', 'approved', 'rejected');
```

O `.down.sql` apaga os dois índices e a tabela.

## Contrato de erros

| Status | `type`                     | Quando                                                                          | O que a pessoa lê                                              |
| ------ | -------------------------- | ------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| 409    | `proposal-draft`           | PDF de um rascunho                                                              | "Gere o link antes de baixar o PDF."                           |
| 404    | `invalid-link`             | PDF ou logo por link vencido, trocado, cancelado ou inventado: os quatro iguais | A página do link que não vale                                  |
| 404    | `not-found`                | Empresa sem logo                                                                | Nada: a tela não pede a imagem                                 |
| 422    | `validation`, campo `logo` | Veja abaixo                                                                     | —                                                              |
| 413    | `payload-too-large`        | Logo acima de 1 MB                                                              | "A imagem passa de 1 MB. Use uma menor."                       |
| 429    | `rate-limited`             | Limites acima                                                                   | O texto que já existe                                          |
| 503    | `busy`                     | Mais de 5 s esperando a vez                                                     | "Muitos PDFs sendo gerados agora. Tente de novo em instantes." |

Códigos do campo `logo`: `required`; `unsupported` "Use uma imagem PNG ou JPEG."; `too_large` "A imagem passa de 4.000 × 4.000 pixels."; `unreadable` "Não foi possível ler esta imagem. Tente salvá-la de novo."

## Arquivos

| Arquivo                                             | Papel                                           |
| --------------------------------------------------- | ----------------------------------------------- |
| `apps/api/crates/documents/src/lib.rs`              | `Sheet`, `render` e o `World` fechado           |
| `apps/api/crates/documents/src/text.rs`             | Deixa um texto imprimível                       |
| `apps/api/crates/documents/src/sheet.typ`           | O modelo                                        |
| `apps/api/crates/documents/fonts/`                  | Quatro TTF e a licença                          |
| `apps/api/src/shared/pdf.rs`                        | Fila de 2 vagas e resposta HTTP                 |
| `apps/api/src/modules/tenants/logo.rs`              | Conferir, regravar, guardar e ler a logo        |
| `apps/api/src/modules/dashboard/`                   | `routes`, `service`, `repo` e `dto`             |
| `apps/web/src/lib/features/dashboard/`              | Cartões, gráfico, atividades e próximos passos  |
| `apps/web/src/lib/features/tenants/LogoForm.svelte` | Envio e remoção da logo                         |
| `apps/web/src/lib/server/api/file.ts`               | Entrega um arquivo da API ou uma página de erro |

---

### Task 1: Medir o Typst antes de construir em cima

**Files:**

- Create: `apps/api/crates/documents/{Cargo.toml,src/lib.rs,src/sheet.typ,fonts/*}`
- Modify: `apps/api/Cargo.toml` (`[workspace]`, dependência `documents`), `apps/api/deny.toml`, `docs/security/security-test-results.md`

**Interfaces:**

- Produces: `documents::render(sheet: &Sheet) -> Result<Vec<u8>, RenderError>`, ainda com uma folha simples: título, tabela de itens e total.

- [x] **Step 1: Anotar o tempo de hoje.** No computador de desenvolvimento, com tudo já compilado, mudar uma linha de `apps/api/src/modules/budgets/service.rs` e rodar `cargo build` três vezes. Anotar a mediana e o tamanho do executável final.
- [x] **Step 2: Criar o crate** com as bibliotecas da tabela e o modelo mínimo. `[workspace] members = ["crates/documents"]` fica em `apps/api/Cargo.toml`, porque os `[profile]` só valem na raiz.
- [x] **Step 3: Medir de novo**, do mesmo jeito, e mais: primeira compilação inteira; PDF de 200 itens em desenvolvimento e na versão final (mediana de 20); memória da API antes e depois de 100 PDFs; tamanho do executável.
- [x] **Step 4: Decidir.** Recompilar até 30 s mais lento **e** PDF final em até 3 s: seguir. Senão, **parar** e comparar as medidas e a alternativa, `forme-pdf`. Se só o PDF em desenvolvimento for lento, usar `opt-level = 2` nos pacotes do Typst em `[profile.dev.package]` e medir a compilação outra vez.
- [ ] **Step 5: `cargo deny check`.** (Licenças conferidas à mão em 2026-12-29; a ferramenta roda no GitHub depois do push.) A especificação espera avisos de duas bibliotecas de fontes sem manutenção. A política recusa dependências sem versão, e um crate local conta como uma: ligar `allow-wildcard-paths`, que só vale para crates não publicados. Conferir também as licenças do que vem com o Typst; uma licença nova na lista precisa ser permissiva. Cada exceção vai com o identificador, o motivo e a data de revisão em `deny.toml` e em `docs/security/vulnerability-management.md`, seção 4.
- [x] **Step 6: Registrar as medidas** em `security-test-results.md`, na seção "Etapa 5, bloco 4".
- [x] **Step 7: Commit** `feat(api): gerador de PDF medido`

### Task 2: O documento em PDF

**Files:**

- Modify: `apps/api/crates/documents/src/{lib.rs,sheet.typ}`, `.github/workflows/ci.yml`, `scripts/api.ps1` (`--workspace` em `test` e `clippy`, `--all` em `fmt`)
- Create: `apps/api/crates/documents/src/text.rs`
- Test: no próprio crate

**Interfaces:**

- Produces:

```rust
/// Tudo já formatado em português: o crate não faz contas.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Sheet {
    pub heading: String,          // "Proposta 12" ou "Orçamento 12"
    pub facts: Vec<String>,       // "Versão 2", "Enviada em 26/12/2026", "Válida até 10/01/2027"
    pub notice: Option<String>,   // "Esta proposta foi cancelada."
    pub title: String,
    pub company: Vec<String>,     // o nome primeiro
    pub customer: Vec<String>,    // o nome primeiro
    pub intro: Option<String>,
    pub items: Vec<SheetItem>,
    pub totals: Vec<(String, String)>, // o último é o total, em destaque
    pub closing: Option<(String, String)>, // ("Condições", texto) ou ("Observações", texto)
    #[serde(skip)]
    pub logo: Option<Vec<u8>>,    // PNG
}
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct SheetItem {
    pub name: String,
    pub description: Option<String>,
    pub quantity: String,
    pub unit_price: String,
    pub discount: Option<String>,
    pub total: String,
}
#[derive(Debug, thiserror::Error)]
#[error("falha ao gerar o PDF: {0}")]
pub struct RenderError(String);
pub fn render(sheet: &Sheet) -> Result<Vec<u8>, RenderError>;
/// Em text.rs. Aplicado a todo texto antes de virar dado.
pub(crate) fn printable(text: &str, covers: impl Fn(char) -> bool) -> String;
```

**Como os dados chegam ao modelo:** `Library::builder().with_inputs(…)` com duas entradas: `data`, o `Sheet` em JSON, lido por `json(bytes(sys.inputs.data))`; e `logo`, os bytes, lidos por `image(sys.inputs.logo)`. No `World`, `source` só conhece o modelo, `file` sempre devolve `FileError::AccessDenied`, e `today` devolve `None`. Quebras de linha viram `linebreak()` no modelo.

**`printable`, nesta ordem:** remove os emojis **que a fonte não cobre** (`U+1F000` em diante e `U+2600` a `U+27BF`) e o que os combina (`U+FE0F`, `U+200D`, `U+20E3`), e junta os espaços que sobrarem; assim, um ✓ que a Inter tenha continua lá; troca por `?` cada caractere visível que a fonte não cobre; põe `U+200B` (quebra invisível) a cada 6 caracteres de uma palavra com mais de 24. (Eram 24; com desconto e valores altos, a coluna do item é mais estreita que isso.)

**O modelo:** A4, margens de 20 mm, Inter 10 pt, `lang: "pt"`, `region: "BR"`, título do arquivo igual a `heading`. Colunas: Item, Quantidade, Preço, Desconto (só se algum item tiver) e Total. `table.header(repeat: true)`, linhas que não se partem entre páginas, a não ser as que não cabem em uma (a descrição pode ter centenas de quebras de linha), totais que não se separam da última linha da tabela, e rodapé "Proposta 12 · Página 1 de 9". A logo ocupa até 40 × 20 mm, com o nome da empresa como texto alternativo.

Os testes leem o texto percorrendo `PagedDocument` (`FrameItem::Text`), sem biblioteca nova.

- [x] **Step 1: Testes que falham**

| Teste                                              | Verificação                                                                                                             |
| -------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `cabecalho_repete_em_cada_pagina`                  | 200 itens: mais de uma página, e "Quantidade" aparece uma vez em cada página que tem itens                              |
| `codigo_do_typst_sai_como_foi_digitado`            | `#eval("1+1")`, `$x$`, `*a*`, `@b`, `= T`, `#image("/etc/passwd")` e `// c` em **todos** os campos de texto saem iguais |
| `gerador_nao_alcanca_arquivos`                     | `World::file` e `World::source` com outro caminho e com um pacote: recusados                                            |
| `emoji_some_e_letra_sem_desenho_vira_interrogacao` | "Festa 🎉 da Ana" → "Festa da Ana"; "山田" → "??"; o PDF é gerado                                                       |
| `palavra_enorme_nao_invade_a_coluna`               | Nome de 120 letras sem espaço: nenhum texto da coluna Item passa do limite dela                                         |
| `quebras_de_linha_sao_mantidas`                    | "a\n\nb" ocupa três linhas                                                                                              |
| `total_nao_fica_sozinho`                           | Com 1 a 60 itens, o total está sempre na mesma página que o último item                                                 |
| `coluna_de_desconto_so_se_houver`                  | Com e sem desconto                                                                                                      |
| `modelo_passa_na_norma_de_acessibilidade`          | `PdfStandards::new(&[PdfStandard::Ua_1])` com logo e 200 itens: sem erro                                                |
| `textos_no_limite`                                 | 200 itens com descrição de 500, apresentação de 5.000 e condições de 10.000: gera                                       |
| `memoria_e_esvaziada`                              | Um texto único do primeiro PDF não aparece no segundo, e `comemo::evict(0)` roda também quando a geração falha          |

- [x] **Step 2: Ver falhar** com `cargo test -p documents`.
- [x] **Step 3: Implementar** `render` e `printable`.
- [x] **Step 4: Ver passar** o mesmo comando. Abrir um PDF de exemplo, converter as páginas em imagem e olhar: margens, alinhamento dos números e a logo.
- [x] **Step 5: Commit** `feat(api): folha de orçamentos e propostas em PDF`

### Task 3: A logo na API

**Files:**

- Create: a migration deste plano (`.up.sql` e `.down.sql`), `apps/api/src/modules/tenants/logo.rs`
- Modify: `modules/tenants/{mod.rs,routes.rs,dto.rs}`, `shared/rate_limit.rs`, `apps/api/Cargo.toml` (`image`)
- Test: `apps/api/tests/api/{tenant_logo.rs,records_schema.rs,tenant_isolation.rs}`, testes unitários em `logo.rs`

**Interfaces:**

- Produces:
  - `logo::clean(bytes: &[u8]) -> Result<Vec<u8>, FieldError>`, pura. Roda em `spawn_blocking`, com uma vaga só.
  - `logo::read(tx: &mut TenantTx) -> Result<Option<Vec<u8>>, AppError>`
  - `rate_limit::TENANT_LOGO`: `Limit::new("tenant_logo", 10, HOUR)`
  - `TenantDetails.logo_updated_at: Option<OffsetDateTime>`

| Rota                                       | Acesso          | Resposta                          |
| ------------------------------------------ | --------------- | --------------------------------- |
| `GET /v1/t/{slug}/logo`                    | Membro          | 200 `image/png` · 404 `not-found` |
| `PUT /v1/t/{slug}/logo`, a imagem no corpo | `tenant.update` | 204 · 413 · 422 · 429             |
| `DELETE /v1/t/{slug}/logo`                 | `tenant.update` | 204, também sem logo              |

**`clean`, nesta ordem:** formato pelo conteúdo, só PNG ou JPEG (conferir a lista **explicitamente**: o Typst ativa GIF e WebP na mesma biblioteca); dimensões pelo cabeçalho, antes de decodificar; decodificar com `Limits` de 4.000 × 4.000 e 64 MB; aplicar a rotação do EXIF; reduzir a 512 de lado, sem nunca ampliar; converter para RGBA de 8 bits; gravar PNG.

Auditoria: `tenant.logo_updated` e `tenant.logo_removed`, sem a imagem. Remover sem ter logo não audita.

- [x] **Step 1: Testes que falham**

| Teste                                       | Verificação                                                                                                             |
| ------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `logo_vira_png_pequeno`                     | PNG 2.000 × 1.000 → PNG 512 × 256. JPEG → PNG. 100 × 50 continua 100 × 50. A transparência fica                         |
| `foto_do_celular_fica_em_pe`                | JPEG 300 × 200 com EXIF 6 → 200 × 300, com o canto certo da cor certa                                                   |
| `nada_escondido_sobrevive`                  | Texto depois do fim do PNG, num bloco `tEXt` e no EXIF: ausente do resultado                                            |
| `o_que_nao_e_imagem_e_recusado`             | SVG, GIF, WebP, HTML e PDF com `Content-Type: image/png`: `unsupported`. Vazio: `required`. PNG cortado: `unreadable`   |
| `imagem_gigante_e_recusada_sem_abrir`       | PNG de poucos KB que declara 50.000 × 50.000: `too_large`, sem alocar a imagem                                          |
| `mais_de_1_mb`                              | 1.048.576 bytes passa do limite de corpo; um a mais: 413                                                                |
| `quem_pode_trocar`                          | Dono e Administrador trocam; Vendas e Leitura: 403, mas leem                                                            |
| `logo_de_outra_empresa`                     | `GET`, `PUT` e `DELETE` pelo endereço de outra: 404, e a dela não muda                                                  |
| `limite_de_trocas`                          | A 11ª em 1 h: 429. As recusadas por formato também contam                                                               |
| `link_ve_a_logo_so_enquanto_ve_o_documento` | Direto no banco: enviada, vista, aprovada e recusada leem 1; vencida e inventada, 0; escrever pelo link atinge 0 linhas |
| `troca_e_auditoria_andam_juntas`            | Com a auditoria quebrada: 500, e a logo antiga continua                                                                 |

- [x] **Step 2: Aplicar a migration e ver falhar** `tenant_logo::`. **Step 3: Implementar. Step 4: Ver passar.**
- [x] **Step 5: Commit** `feat(api): logo da empresa`

### Task 4: Fila de geração e PDF da empresa

**Files:**

- Create: `apps/api/src/shared/pdf.rs`, `apps/api/src/modules/proposals/sheet.rs`
- Modify: `app.rs` (`AppState.pdf: PdfQueue`), `cli.rs`, `shared/{error.rs,rate_limit.rs}`, `modules/{budgets,proposals}/{routes.rs,service.rs}`, `tests/api/common/app.rs`
- Test: `apps/api/tests/api/pdf.rs`, unitários em `pdf.rs` e `sheet.rs`

**Interfaces:**

- Consumes: `documents::{Sheet, render}`, `logo::read`, `StoredDocument`, `repo::live`.
- Produces:
  - `PdfQueue::new(slots: usize, wait: Duration)` e `PdfQueue::render(&self, sheet: Sheet) -> Result<Vec<u8>, AppError>`. A vaga (`OwnedSemaphorePermit`) entra na tarefa de `spawn_blocking`: quem desiste não a devolve antes da hora. Sem vaga a tempo: `AppError::Busy`.
  - `pdf::response(name: &str, bytes: Vec<u8>) -> Response`, com `application/pdf` e `Content-Disposition: attachment`.
  - `sheet::proposal(doc: &ProposalDocument, notice: Option<String>, logo: Option<Vec<u8>>) -> Sheet`
  - `sheet::budget(doc: &StoredDocument, logo: Option<Vec<u8>>) -> Sheet`, com título, observações e validade de `source`.
  - `sheet::notice(state: ProposalState, closed_on: Option<Date>, by: Option<Signer>) -> Option<String>`. `Signer::{Client, Company}` separa quem aprovou pelo link de quem a empresa registrou
  - `rate_limit::PDF_USER` (20 em 1 min). O `PDF_IP` (10 em 1 min) nasce na Task 5, que é quem o usa
  - `AppError::ProposalDraft` → 409 `proposal-draft`

| Rota                                  | Acesso | Resposta                                     |
| ------------------------------------- | ------ | -------------------------------------------- |
| `GET /v1/t/{slug}/budgets/{id}/pdf`   | Membro | 200 · 404 · 429 · 503                        |
| `GET /v1/t/{slug}/proposals/{id}/pdf` | Membro | 200 · 404 · 409 `proposal-draft` · 429 · 503 |

**Textos de `notice`:** enviada e visualizada, nenhum; aprovada, "Aprovada por Maria Souza em 26/12/2026." ou, se a empresa registrou, "Registrada como aprovada por _empresa_ em …"; recusada, igual, com "Recusada"; vencida, "Esta proposta venceu em …"; cancelada, "Esta proposta foi cancelada em … e não vale mais."

**Ordem de um pedido:** limite → fotografia do banco (documento, logo) → fechar a transação → gerar → auditoria `budget.exported` ou `proposal.exported` com `{"number": 12}` → responder. **Nenhuma conexão fica presa durante a geração**: duas gerações lentas não podem parar a API.

Orçamento com proposta aprovada usa o documento congelado inteiro, inclusive os dados da empresa e do cliente. Sem ela, a folha é montada na hora com `document::build`.

- [x] **Step 1: Testes que falham**

| Teste                                   | Verificação                                                                                                                      |
| --------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `pdf_do_orcamento_e_da_proposta`        | 200, começa com `%PDF`, `orcamento-12.pdf`, `proposta-12.pdf` e, na versão 2, `proposta-12-v2.pdf`                               |
| `titulo_nao_vai_para_o_nome_do_arquivo` | Título com `"`, `/` e quebra de linha: o mesmo nome fixo                                                                         |
| `pdf_de_outra_empresa`                  | As duas rotas pelo endereço de outra empresa e com `id` alheio: 404, sem auditoria                                               |
| `rascunho_nao_tem_pdf`                  | 409 `proposal-draft`                                                                                                             |
| `aprovado_exporta_o_que_foi_aprovado`   | Orçamento, cliente e empresa mudados depois da aprovação: `sheet::budget` traz os valores antigos                                |
| `folha_mascara_o_cpf`                   | O CPF do cliente nunca aparece inteiro nas duas folhas; e-mail, telefone e endereço dele não aparecem                            |
| `folha_diz_que_nao_vale_mais`           | Cada situação e o texto exato acima                                                                                              |
| `todas_as_funcoes_exportam`             | Leitura: 200                                                                                                                     |
| `tres_ao_mesmo_tempo`                   | Com 2 vagas presas, o terceiro espera; passados 5 s, 503. Se quem ocupava desistir, a vaga continua ocupada até a geração acabar |
| `gerar_nao_prende_conexao`              | Banco com 1 conexão e uma geração parada: outro pedido ao banco responde                                                         |
| `limite_por_pessoa`                     | O 21º em 1 min: 429 com `Retry-After`; outra pessoa passa                                                                        |
| `exportar_e_auditoria_andam_juntos`     | Auditoria quebrada: 500 e nenhum byte do PDF. Um 503 não deixa registro                                                          |

- [x] **Step 2: Ver falhar** `pdf::`. **Step 3: Implementar. Step 4: Ver passar.**
- [x] **Step 5: Commit** `feat(api): PDF de orçamentos e propostas`

### Task 5: PDF e logo pelo link

**Files:**

- Modify: `modules/proposals/{public.rs,routes.rs,dto.rs}`, `modules/tenants/proposal_link.rs`
- Test: `apps/api/tests/api/proposal_link.rs`

**Interfaces:**

- Consumes: `PdfQueue::render`, `sheet::{proposal, notice}`, `PDF_IP`.
- Produces: `ProposalLinkTx::logo(&mut self) -> Result<Option<Vec<u8>>, AppError>`; `PublicProposal.logo: bool`, falso quando venceu.

| Rota, com `{"token"}` no corpo   | Resposta                                              |
| -------------------------------- | ----------------------------------------------------- |
| `POST /v1/public/proposals/pdf`  | 200 · 404 `invalid-link` · 429 · 503                  |
| `POST /v1/public/proposals/logo` | 200 `image/png` · 404 `invalid-link`, também sem logo |

Saiu diferente: `LinkedProposal` ganhou `has_logo`, e `ProposalLinkTx` ganhou `closed_on()`, para o PDF dizer o dia da resposta. O limite `PDF_IP` só conta depois de o link existir. O caso `pdf_de_link_que_nao_vale` ficou nos testes que já comparavam as respostas, `todo_link_que_nao_vale_responde_igual` e `vencida_nao_entrega_nada`; a fila cheia tem o seu, `fila_do_pdf_pelo_link`.

- [x] **Step 1: Testes que falham**

| Teste                                 | Verificação                                                                                                  |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| `cliente_baixa_o_pdf`                 | Enviada, aprovada e recusada: 200, com o nome de arquivo fixo. Não conta como visualização e não cria evento |
| `pdf_de_link_que_nao_vale`            | Vencida, trocada, cancelada, inventada e malformada: respostas **idênticas** (`fingerprint`), nas duas rotas |
| `membro_tambem_baixa_pelo_link`       | 200                                                                                                          |
| `limite_por_endereco`                 | O 11º em 1 min do mesmo IP: 429; de outro IP, 200. Links inventados não gastam a fila                        |
| `logo_nova_vale_para_proposta_antiga` | Trocar a logo depois do envio muda a imagem, e o `document` gravado continua igual                           |

- [x] **Step 2: Ver falhar** `proposal_link::`. **Step 3: Implementar. Step 4: Ver passar.**
- [x] **Step 5: Commit** `feat(api): PDF e logo pelo link da proposta`

### Task 6: O painel na API

**Files:**

- Create: `apps/api/src/modules/dashboard/{mod.rs,routes.rs,service.rs,repo.rs,dto.rs}`
- Modify: `modules/mod.rs`, `openapi.rs`
- Test: `apps/api/tests/api/dashboard.rs`

**Interfaces:**

- Produces: `GET /v1/t/{slug}/dashboard?period=30d|90d|12m`, para qualquer membro. Sem `period`, `30d`; outro valor, 422.

```rust
pub struct Dashboard {
    pub started: bool,             // já teve algum orçamento, mesmo arquivado ou excluído depois
    pub customers: i64,
    pub budgets: Amount,           // criados no período
    pub open: Amount,              // hoje
    pub approved: Amount,          // no período
    pub closed: i64,               // aprovados + recusados + vencidos no período
    pub conversion: Option<i16>,   // 0 a 100; vazio sem nenhum encerrado
    pub points: Vec<Point>,
    pub activities: Vec<Activity>, // até 10, a mais nova primeiro
}
pub struct Amount { pub count: i64, pub total: Money }
pub struct Point { pub day: Date, pub sent: Money, pub approved: Money }
pub enum ActivityKind { Created, Sent, Viewed, Approved, Rejected }
pub struct Activity {
    pub kind: ActivityKind,
    pub budget_id: Uuid,
    pub proposal_id: Option<Uuid>,
    pub number: i32,
    pub customer: String,
    pub by_company: bool,          // numa resposta, quem registrou foi a empresa
    pub at: OffsetDateTime,
}
```

`started` lê `budget_counters`, que não volta atrás quando um orçamento é excluído. `approved` e `closed` são **somas dos pontos**, feitas em Rust. `conversion` arredonda para o inteiro mais próximo. O valor de um orçamento criado e já aprovado é o aprovado, como na lista.

**Primeiro dia (`from`)**, numa consulta antes das outras, com `from_at`, a meia-noite dele em São Paulo: `30d`, `app_today() - 29`, passo `day`; `90d`, `app_today() - 89`, passo `week`; `12m`, dia 1º de 11 meses atrás, passo `month`.

**A consulta dos pontos**, ensaiada (`$1` empresa, `$2` `from`, `$3` `from_at`, `$4` passo):

```sql
WITH last AS (
  -- A última versão enviada de cada orçamento, e só ela.
  SELECT DISTINCT ON (budget_id) status, total, sent_at, closed_at, valid_until
  FROM proposals WHERE tenant_id = $1 AND status <> 'draft'
  ORDER BY budget_id, version DESC
), days AS (
  SELECT total, status = 'approved' AS approved,
    CASE WHEN sent_at >= $3 THEN (sent_at AT TIME ZONE 'America/Sao_Paulo')::date END AS sent_on,
    -- Uma vencida conta no dia em que venceu, mesmo que ninguém a tenha aberto depois.
    CASE WHEN status = 'sent' AND valid_until < app_today() THEN valid_until
         WHEN status IN ('approved', 'rejected', 'expired') AND closed_at >= $3
         THEN (closed_at AT TIME ZONE 'America/Sao_Paulo')::date END AS closed_on
  FROM last
), facts AS (
  SELECT sent_on AS day, sum(total) AS sent, 0::numeric AS approved,
         0::bigint AS approvals, 0::bigint AS closings
  FROM days WHERE sent_on >= $2 GROUP BY 1
  UNION ALL
  SELECT closed_on, 0, coalesce(sum(total) FILTER (WHERE approved), 0),
         count(*) FILTER (WHERE approved), count(*)
  FROM days WHERE closed_on >= $2 GROUP BY 1
), sums AS (
  SELECT date_trunc($4, day::timestamp)::date AS step, sum(sent) AS sent,
         sum(approved) AS approved, sum(approvals) AS approvals, sum(closings) AS closings
  FROM facts GROUP BY 1
)
SELECT greatest(p::date, $2) AS day, coalesce(sent, 0) AS sent, coalesce(approved, 0) AS approved,
       coalesce(approvals, 0) AS approvals, coalesce(closings, 0) AS closings
FROM generate_series(date_trunc($4, $2::timestamp), app_today()::timestamp,
                     ('1 ' || $4)::interval) p
LEFT JOIN sums ON sums.step = p::date
ORDER BY 1
```

As outras duas: contagens (clientes não arquivados, criados desde `from_at`, em aberto) e atividades, que junta os 10 orçamentos e os 10 eventos mais novos e fica com 10. As três usam `access.snapshot`, para os números serem do mesmo instante.

Saiu diferente: uma proposta com situação `expired` conta pelo `valid_until`, e não pelo `closed_at`. Assim ela conta no dia em que venceu, e não no dia em que alguém percebeu, como pede a seção 4.7. Ganhou um teste a mais, `vencida_conta_no_dia_em_que_venceu`. De passagem, o teste `cpf_inteiro_nao_entra_no_documento` deixou de falhar ao acaso: um identificador sorteado às vezes continha os números que ele procura.

- [x] **Step 1: Testes que falham**

| Teste                                       | Verificação                                                                                                                                                     |
| ------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `cada_indicador_segue_a_definicao`          | Os oito orçamentos da [tabela do ensaio](#ensaio-no-banco): em aberto 1 (210.00), aprovadas 2 (820.00), encerrados 3, conversão 67, e os pontos nos dias certos |
| `vencida_seguida_de_aprovada_conta_uma_vez` | Conversão 100, e não 50                                                                                                                                         |
| `sem_encerrados_a_taxa_e_vazia`             | `null`, nunca 0. Com uma recusada: 0                                                                                                                            |
| `cartoes_sao_a_soma_do_grafico`             | Nos três períodos, `approved.total` é a soma de `points[].approved`                                                                                             |
| `dia_de_sao_paulo`                          | Aprovada às 02:30 UTC conta no dia anterior                                                                                                                     |
| `pontos_de_cada_periodo`                    | 30 pontos por dia; 13 ou 14 por semana, o primeiro em `from` e os outros em segundas; 12 por mês, sempre no dia 1º. Dias vazios vêm com zero                    |
| `aprovado_vale_o_que_foi_aprovado`          | Orçamento editado depois do envio: "criados" soma o valor aprovado                                                                                              |
| `arquivados_continuam_contando`             | Orçamento arquivado conta; cliente arquivado, não                                                                                                               |
| `atividades_recentes`                       | 10, na ordem; rascunho, troca de link e cancelamento não aparecem; `by_company` certo nos dois casos                                                            |
| `painel_so_da_propria_empresa`              | Duas empresas com dados: nenhum número se mistura. Quem não participa: 404                                                                                      |
| `empresa_nova`                              | `started` falso, totais zero e pontos zerados. Depois de criar e excluir um orçamento, verdadeiro                                                               |

- [x] **Step 2: Ver falhar** `dashboard::`. **Step 3: Implementar. Step 4: Ver passar.**
- [x] **Step 5: Commit** `feat(api): painel da empresa`

### Task 7: PDF e logo no site

**Files:**

- Create: `lib/server/api/file.ts`, `lib/features/tenants/LogoForm.svelte`; `+server.ts` em `(app)/t/[slug=slug]/orcamentos/[id=uuid]/pdf`, `(app)/t/[slug=slug]/propostas/[id=uuid]/pdf`, `p/[token]/pdf` e `p/[token]/logo`
- Modify: `ProposalDocument.svelte` (`logo?: string`), páginas de orçamento, proposta, `/p/[token]` e configurações, `lib/api/problem.ts`, `compose.yaml` e `playwright.accounts.config.ts` (`BODY_SIZE_LIMIT` `2M`)
- Test: `file.spec.ts`, `logo-form.svelte.spec.ts`, `proposal-document.svelte.spec.ts` e os testes das páginas

**Interfaces:**

- Produces: `deliver(event: RequestEvent, upstream: Response): Response`. Repassa só `content-type` e `content-disposition`, com `cache-control: private, no-store`. Se a API recusou, chama `error()` com o texto do contrato, para a pessoa ver uma página, e não um JSON.

**Na tela:**

- "Baixar PDF" é um link comum, sem o atributo `download`: assim um erro abre a página de erro em vez de baixar um arquivo quebrado. Fica no orçamento salvo e com itens, na proposta que não é rascunho e na página do cliente, longe de Aprovar e Recusar. No orçamento com mudanças por salvar, uma linha avisa: "O PDF traz a última versão salva."
- Logo em Configurações, para quem tem `tenant.update`: a imagem atual sobre fundo claro, "Escolher imagem", "Remover" e a ajuda "PNG ou JPEG, até 1 MB. Aparece nas propostas e nos PDFs, inclusive nas já enviadas." O navegador confere tamanho e tipo antes de enviar. Sem JavaScript, o formulário funciona.
- A imagem usa `?v=` com a data da troca, para a nova aparecer na hora. Na folha, altura máxima de 64 px e `alt` com o nome da empresa.

Saiu diferente:

- **O SvelteKit não usa as páginas de erro do site numa rota de arquivo.** Ele mostraria a página padrão dele, em inglês. Entrou `src/error.html`, em português, com o motivo e "Tentar de novo" quando adianta. Por isso o texto do link que não vale diz tudo sozinho: "Este link não vale mais. Peça um novo para quem enviou a proposta."
- `deliver` recebe o resultado do cliente da API (`{ response, data, error }`), e não a `Response`: a recusa já vem lida.
- "Muitos PDFs sendo gerados agora" vale só nas rotas de arquivo. O `busy` também é a resposta do login e da logo, e lá o texto estaria errado.
- Com mudanças por salvar no orçamento, o PDF abre em outra aba, que fecha sozinha. Na mesma, o navegador perguntaria se a pessoa quer sair sem salvar.
- Quem baixa com a sessão encerrada volta, depois de entrar, para a página do documento, e não para o arquivo.
- A logo tem um campo de arquivo comum e "Enviar imagem", com ou sem JavaScript. A escolha avisa na hora do que está errado, e "Remover" pergunta antes.

- [x] **Step 1: Testes que falham**

| Teste                                   | Verificação                                                                |
| --------------------------------------- | -------------------------------------------------------------------------- |
| `entrega o arquivo`                     | Só os cabeçalhos permitidos saem; nenhum `set-cookie`                      |
| `mostra uma página quando a API recusa` | 404, 409, 429 e 503 viram `error()` com o texto do contrato                |
| `o link vencido não oferece o PDF`      | A página do cliente vencida não tem o link nem pede a logo                 |
| `rascunho não oferece o PDF`            | Nem na página, nem no orçamento sem itens                                  |
| `recusa antes de enviar`                | Arquivo de 1.048.577 bytes e `image/svg+xml`: aviso no campo, nenhum envio |
| `folha com e sem logo`                  | Com logo, uma imagem com o nome da empresa; sem logo, nenhuma imagem       |

- [x] **Step 2: Ver falhar. Step 3: Implementar. Step 4: Ver passar** com `pnpm --filter web test:unit`.
- [x] **Step 5: Commit** `feat(web): PDF e logo`

### Task 8: O painel no site

**Files:**

- Create: `lib/features/dashboard/{Indicators.svelte,SentApprovedChart.svelte,RecentActivity.svelte,NextSteps.svelte,PeriodLinks.svelte,dashboard.ts}`, `(app)/t/[slug=slug]/+page.server.ts`
- Modify: `(app)/t/[slug=slug]/+page.svelte`, `lib/components/ui/chart/LineChart.svelte` (marcas do eixo espaçadas)
- Test: `dashboard.spec.ts`, `dashboard.svelte.spec.ts`

**Interfaces:**

- Consumes: `GET /v1/t/{slug}/dashboard`, `LazyLineChart`, `formatCurrency`, `formatDay`.
- Produces: `parsePeriod(value: string | null): '30d' | '90d' | '12m'`; `pointLabel(day: string, period): string` ("26/12", "Semana de 21/12" e "dez. 2026"); `activityText(activity): string`.

**Na tela:**

- O período fica no endereço (`?periodo=90d`), em três links com `aria-current`. Funciona sem JavaScript e com o botão Voltar. Um valor desconhecido vira 30 dias.
- Cinco cartões, cada um com o número, o valor e **a definição numa linha curta**: "Clientes ativos hoje", "Criados no período", "Enviadas e no prazo, hoje", "Aprovadas no período", "Aprovados entre os encerrados: 2 de 3". Sem encerrados, a taxa mostra "—" e "Nenhuma proposta encerrada no período".
- O gráfico só é carregado quando entra na tela (`IntersectionObserver`). Abaixo, "Ver os números" abre uma tabela com os mesmos dados, que também atende quem usa leitor de tela ou está sem JavaScript.
- Atividades: "Ateliê Lume aprovou a proposta 12" quando foi o cliente; "Proposta 12 registrada como aprovada pela equipe" quando foi a empresa.
- Empresa nova: "Cadastre um cliente" e "Monte o primeiro orçamento", com o que já foi feito marcado, no lugar dos cartões. Quem só lê vê o texto sem os botões.
- Se o painel falhar, o Início abre com um aviso e "Tentar de novo". O resto do menu continua funcionando.

Saiu diferente:

- No eixo, a semana é só "21/12": "Semana de 21/12" não cabe a 375 px. O nome completo está na tabela.
- Sem nada enviado nem aprovado no período, a tela diz isso no lugar do gráfico e da tabela.
- "Novo orçamento" foi para o alto do Início, e "Convidar pessoas" ficou abaixo dos próximos passos, só para quem pode.
- Os testes da carga e da página ficaram junto da rota (`page.server.spec.ts` e `page.svelte.spec.ts`).

- [x] **Step 1: Testes que falham**

| Teste                                                    | Verificação                                                           |
| -------------------------------------------------------- | --------------------------------------------------------------------- |
| `período do endereço`                                    | Os três valores, ausente e inventado                                  |
| `taxa vazia é um traço`                                  | `null` → "—"; `0` → "0%"                                              |
| `resposta registrada pela empresa não parece do cliente` | Os dois textos exatos                                                 |
| `tabela e gráfico têm os mesmos números`                 | Um por ponto, com os valores em reais                                 |
| `empresa nova vê os próximos passos`                     | Sem cartões; com `customers` maior que zero, o primeiro passo marcado |
| `leitura não vê botões que não pode usar`                | Sem `customers.write` e `budgets.write`                               |
| `eixo legível a 375 px`                                  | 30 pontos: nenhuma marca se sobrepõe                                  |

- [x] **Step 2: Ver falhar. Step 3: Implementar. Step 4: Ver passar.**
- [x] **Step 5: Commit** `feat(web): painel da empresa`

### Task 9: Demonstração, ponta a ponta e medições

**Files:**

- Modify: `apps/api/src/cli.rs`, `tests/api/seed_demo.rs`, `tests/accounts/{proposals,budgets,tenants,a11y}.e2e.ts`, `infra/docker/api.Dockerfile` (se faltar algo ao crate)
- Create: `tests/accounts/dashboard.e2e.ts`

**`seed-demo`** monta a API em memória (`build_router` com `tower::ServiceExt::oneshot`) e usa as rotas normais, com a sessão da pessoa criada. Cria 4 clientes, 6 itens de catálogo e 6 orçamentos: sem proposta, com rascunho, enviada, vista, aprovada e recusada. **Todo** nome de cliente, item e título termina em "(demonstração)". Tudo fica com a data de hoje, porque o banco não deixa inventar a data de um envio: o gráfico da demonstração tem um ponto só.

Saiu diferente:

- A demonstração ficou em `src/demo.rs`, e não em `cli.rs`. Ela recebe o `AppState`, e os testes a chamam do mesmo jeito que o comando.
- **"Remover" a logo não perguntava nada sem JavaScript.** O teste de ponta a ponta achou, e agora a página pergunta, como em "Excluir".
- As quebras de propósito mostraram dois testes que faltavam: a conexão solta antes de gerar o PDF da proposta, em `gerar_nao_prende_conexao`, e o fuso no começo do período, em `orcamento_criado_conta_no_dia_de_sao_paulo`.
- Medido na nuvem, e não no computador de desenvolvimento. **O painel de 12 meses ficou em 101 ms, 1 ms acima da meta**; os outros dois períodos, dentro dela.
- `tests/accounts` rodou com 3 cenários ao mesmo tempo, porque a nuvem tem 4 processadores.
- `api.Dockerfile` não precisou mudar: ele já copiava a pasta do gerador de PDF.

- [x] **Step 1: Testes que falham**

| Teste                                     | Verificação                                                                                                        |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `demonstracao_tem_dados_identificados`    | As seis situações existem; nenhum nome ou título sem "(demonstração)"; nenhum e-mail enviado                       |
| `rodar_de_novo_nao_muda_nada` (já existe) | Continua passando, também para os dados novos                                                                      |
| Cenário "PDF pela empresa e pelo cliente" | Baixa nos dois lados, com o nome certo e `%PDF`; o cliente está sem sessão                                         |
| Cenário "Vencida" (já existe)             | Repete a prova: `/p/<token>/pdf` e `/logo` dão a página do link que não vale                                       |
| Cenário "Logo"                            | Envia, vê na folha e na página do cliente, troca, remove; e sem JavaScript                                         |
| Cenário "Painel"                          | Empresa nova → próximos passos → orçamento, envio e aprovação → os números mudam; troca de período; sem JavaScript |
| Acessibilidade                            | Painel, configurações com logo e folha com logo, nos dois temas, a 375 px e no computador                          |

- [x] **Step 2: Ver falhar. Step 3: Implementar. Step 4: Ver passar** as suítes inteiras: `cargo test --workspace`, Vitest, `tests/accounts` e `tests/e2e`.
- [x] **Step 5: Medir**, com a versão final: PDF de 1, 20 e 200 itens; 10 pedidos ao mesmo tempo; memória depois de 200 PDFs; painel nos três períodos com 20 mil orçamentos; JavaScript inicial de cada página; imagem Docker da API.
- [x] **Step 6: Quebrar de propósito, uma por vez,** e ver um teste falhar: a policy da logo pelo link; a lista de formatos; o limite de dimensões; a vaga presa à tarefa; a conexão solta antes de gerar; o 404 da vencida; `DISTINCT ON` da última versão; o fuso; a auditoria do PDF.
- [x] **Step 7: Commit** `test: PDF, logo e painel de ponta a ponta`

### Task 10: Documentação, revisão e fechamento

- [x] **Step 1:** Marcar os critérios do bloco 4 na especificação, cada um com o arquivo que o prova.
- [x] **Step 2:** Atualizar `threat-model.md` (imagem enviada, PDF, fila), `security-checklist.md`, `security-test-results.md`, `vulnerability-management.md`, ADR-0007 (pacotes a mais, medidas e limites reais), `docs/api/openapi.json` e o README.
- [x] **Step 3:** Revisão independente da ramificação inteira, com o [foco da revisão](#foco-da-revisão). Corrigir o que for importante, cada item com um teste que falhava antes.
- [x] **Step 4:** Relatório em português simples: o que foi feito, o que não foi verificado, cada decisão com o custo de mudar.
- [x] **Step 5, manual:** abrir um PDF no celular, imprimir uma proposta de duas páginas e conferir a logo real. Aprovado em 2026-12-30, na empresa de demonstração.

## Critérios de pronto e onde cada um é provado

| Critério da especificação                          | Tarefa  | Prova                                                                           |
| -------------------------------------------------- | ------- | ------------------------------------------------------------------------------- |
| Medição do Typst registrada e dentro dos limites   | 1, 9    | Tabela em `security-test-results.md`                                            |
| 200 itens repetem o cabeçalho                      | 2       | `cabecalho_repete_em_cada_pagina`                                               |
| Texto que parece código sai como foi digitado      | 2       | `codigo_do_typst_sai_como_foi_digitado`, `gerador_nao_alcanca_arquivos`         |
| Ninguém exporta documento de outra empresa         | 4, 5    | `pdf_de_outra_empresa`, `todo_link_que_nao_vale_responde_igual`                  |
| Arquivo disfarçado, SVG e imagem gigante recusados | 3       | `o_que_nao_e_imagem_e_recusado`, `imagem_gigante_e_recusada_sem_abrir`          |
| Cada indicador com teste da definição              | 6       | `cada_indicador_segue_a_definicao`, `vencida_seguida_de_aprovada_conta_uma_vez` |
| Limites de PDF e metas medidos                     | 4, 5, 9 | `limite_por_pessoa`, `limite_por_endereco` e as medições                        |
| `seed-demo` com dados identificados                | 9       | `demonstracao_tem_dados_identificados`                                          |
| Vencida não entrega PDF (repetido do bloco 3)      | 5, 9    | `vencida_nao_entrega_nada`; cenário "Vencida"                                   |

## Fora deste bloco

Imprimir a partir da tela, escolher cores ou modelos do documento, enviar o PDF por e-mail, exportar o painel, comparar períodos, metas de venda e painel por vendedor. Os limites por plano ficam para a Etapa 6.

## Decisões confirmadas

Confirmadas em 2026-12-29, como estão no plano. Da mais cara para a mais barata de mudar depois.

1. **As bibliotecas da [tabela](#bibliotecas-novas-aprovadas).** Sem elas não há PDF. O painel não depende delas e pode ser feito antes (Tarefas 6 e 8).
2. **O PDF baixado pela equipe diz a situação** quando a proposta foi aprovada, recusada, venceu ou foi cancelada. A alternativa é sair sempre igual ao que o cliente recebeu.
3. **Emojis somem do PDF**, e letras de outros alfabetos, como japonês e árabe, viram "?". A alternativa é embutir mais fontes, com um arquivo bem maior.
4. **Trocar a logo muda também as propostas antigas**, como a especificação já diz. A tela avisa.
5. **Em 90 dias, a primeira e a última semana do gráfico podem ser parciais**, para o gráfico somar o mesmo que os cartões.
6. **A demonstração tem tudo na data de hoje**, porque o sistema não deixa inventar a data de um envio.
