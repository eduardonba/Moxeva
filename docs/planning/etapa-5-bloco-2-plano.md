# Etapa 5, bloco 2 — Orçamentos: plano de implementação

> **Situação:** aprovado em 2026-12-25. As tabelas e as regras foram [ensaiadas no banco de testes](#ensaio-no-banco). Nada do código foi escrito.
>
**Objetivo:** montar um orçamento com itens, descontos e totais certos ao centavo, numerado sem repetição, sem perder o que foi digitado, nem quando a sessão vence no meio.

**Arquitetura:** um módulo novo na API, `budgets`, no molde de `customers`. O cálculo é uma função pura, usada pela prévia, pelo salvamento e pela duplicação, e o banco confere o resultado de novo. O editor guarda uma cópia do que foi digitado na aba do navegador, pede a prévia à API e salva o orçamento inteiro de uma vez, com a `revision` que a pessoa leu.

**Stack:** a do bloco 1. Nenhuma biblioteca nova. O campo com busca usa o Combobox do `bits-ui`, já instalado.

**Especificação:** [etapa-5-modulos-comerciais.md](../specs/etapa-5-modulos-comerciais.md), seções 4.1 (exclusão), 4.2, 4.3, 5, 6.1, 6.3, 7, 9.2, 9.3, 9.4, 10, 11, 12, 13 (**bloco 2**) e 14. ADRs: 0006, 0018 e 0019.

**Depende de:** bloco 1, já terminado. Os nomes dos arquivos de clientes e catálogo citados aqui foram conferidos. As regras de campo novas vão em `lib/schemas/record-fields.ts`, e não em `text.ts`, que as páginas públicas carregam.

## Restrições globais

- Valem as restrições do [plano do bloco 1](etapa-5-bloco-1-plano.md#restrições-globais): SQL só por macros em `src/`, sem `unwrap` fora de testes, textos em português, só tokens de estilo do projeto, nunca `tenant_id` nem `user_id` em corpo, resposta ou endereço.
- **Decimais exatos** (`rust_decimal` e `numeric`), nunca ponto flutuante, nem no navegador. Na API, todo decimal viaja como texto. Casas a mais são recusadas, não arredondadas.
- Dinheiro com 2 casas, quantidade com até 3 e percentual com até 2.
- **Arredondamento comercial:** meio centavo sobe (`MidpointAwayFromZero`). O padrão do `rust_decimal` (`round_dp`) é o bancário, e não pode ser usado.
- Limites: **200** itens por orçamento, quantidade maior que zero, preço a partir de zero, total de até **R$ 999.999.999.999,99** e **20.000** orçamentos por empresa, contando os arquivados.
- Tamanhos, em caracteres: título 120, observações 2.000; no item, nome 120, descrição 500 e unidade 12, como no catálogo.
- A auditoria guarda o **nome dos campos** que mudaram e o **total antes e depois**. Nunca o nome do cliente, o título ou os itens.
- Páginas de 25. No banco, listas e busca em até 50 ms. Prévia de 200 itens em até 50 ms na API.
- A tela espera **300 ms** depois da última tecla antes de pedir prévia ou busca, e cancela o pedido anterior.
- WCAG 2.2 AA nos dois temas, a partir de 375 px. O editor funciona só com o teclado. Ele precisa de JavaScript e avisa quando falta; a lista funciona sem.
- A API e o site abertos nos terminais precisam ser parados antes da Tarefa 1 e voltam ao ar no fim.
- **Uma suíte pesada por vez.** Commits: um por tarefa, na `main`, sem push.

## Ordem de execução

Cada compilação da API leva de 10 a 24 minutos nesta máquina. O plano prevê **duas** até a API ficar pronta, mais as que os erros pedirem:

1. O [ensaio no banco](#ensaio-no-banco) já foi feito, e tudo saiu como esperado.
2. Os testes das Tarefas 1 a 5 são escritos juntos, com os tipos novos como esqueletos que devolvem erro. A migration é aplicada antes, porque as macros do SQLx conferem as consultas contra o banco. **Compilação 1:** ver falhar.
3. Implementação das Tarefas 1 a 5. **Compilação 2:** ver passar. Só então um commit por tarefa.
4. Enquanto a API compila, escrevo os testes e as telas das Tarefas 6 a 8.
5. Com a API pronta, ela é revisada enquanto os testes do site rodam, e o plano do bloco 3 é rascunhado.

## Diferenças em relação à especificação

Cada ponto foi conferido no código ou no texto da especificação.

**Ambíguo ou contraditório**

- **O exemplo de arredondamento da seção 7 não prova a regra.** 1,5 × 33,33 = 49,995 dá 50,00 no arredondamento comercial e também no bancário. O teste ganha 0,5 × R$ 0,25 = 0,125, que dá 0,13 no comercial e 0,12 no bancário. Se errado: nenhum custo.
- **A quantidade não tem máximo na especificação.** Fica em `999999999.999` (`numeric(12,3)`). Sem um teto, a multiplicação poderia passar do que o tipo decimal guarda. Se errado: aumentar a coluna, sem perder dados.
- **O teto de R$ 999.999.999.999,99 vale também antes dos descontos**, para o valor bruto de cada item e para o subtotal. O subtotal é uma coluna `numeric(14,2)`: com só o total limitado, dois itens de R$ 600 bilhões com 50% de desconto passariam no cálculo e dariam erro no banco. Se errado: ninguém percebe com valores reais.
- **"Quem ainda não tem o cliente o cria ali mesmo, só com o nome": a API também exige o tipo**, Pessoa ou Empresa (`CustomerInput.kind`), e o banco usa o tipo para conferir o documento. A tela mostra a escolha, já em Pessoa, como no cadastro. Se errado: tornar o tipo opcional muda tabela, API e telas do bloco 1.
- **A rota da lista não diz como ver os arquivados**, que precisam ser achados para desarquivar. Ela ganha `archived`, igual a clientes e catálogo. Se errado: um filtro a mais.
- **O filtro `state` e a coluna Situação ficam para o bloco 3.** Sem propostas, todo orçamento seria "Sem proposta". Pelo mesmo motivo, a página do cliente mostra por enquanto número, título, data e total. Se errado: nada se perde; a coluna entra junto com o que ela descreve.
- **A especificação não diz o que `search_text` do orçamento contém.** Guarda título e número. O nome do cliente **não** é copiado: ficaria velho quando o cliente mudasse de nome. A busca lê também o `search_text` do cliente, então achar por CPF, e-mail e telefone funciona. Se errado: copiar o nome exige regravar os orçamentos a cada mudança de cliente.
- **A lista vem do mais novo para o mais antigo**, e não em ordem alfabética. Por isso, `budgets` não tem o índice `(tenant_id, search_text, id)`. Quem busca `12` vê primeiro o orçamento 12, e só depois o 112 e os clientes com 12 no telefone. Se errado: mudar a ordem de uma consulta.
- **Desconto zero é o mesmo que nenhum**, e volta como `null`. Se errado: nenhum custo.
- **A validade do orçamento aceita data passada.** Um orçamento reaberto meses depois precisa poder ser salvo. A tela avisa que a data já passou, e a proposta (bloco 3) confere de novo. Se errado: uma regra a mais no formulário.

**Não funcionaria com o código como está**

- **Erros de itens perderiam o número do item.** `shared/validation.rs` junta os erros de listas só com o nome do campo: um preço errado no item 37 apareceria como `unit_price`, sem dizer qual. Passam a vir como `items.36.unit_price`, contando do zero, como no JSON. Nenhuma rota atual tem listas, então nada muda no bloco 1.
- **Ler o orçamento e os itens em duas consultas pode misturar duas versões**, se alguém salvar entre elas: total de uma, itens da outra. As leituras passam a usar uma transação com foto única do banco (`REPEATABLE READ READ ONLY`). Se errado: nenhum; é só leitura.
- **O salvamento vai em JSON por `/api`, e não por form action.** O servidor do site recusa corpos acima de 512 KB, e um formulário comum gasta 6 bytes por letra acentuada e 12 por emoji. Em JSON, o maior orçamento possível tem uns 560 KB: o limite do site (`BODY_SIZE_LIMIT`) sobe para 1 MB já neste bloco, igual ao da API. A especificação previa mexer nele só no bloco 4. O caminho `/api` já existe, com conferência de origem. Se errado: o editor passa a usar `dataType: 'json'` do Superforms.
- **"Novo orçamento" sem JavaScript:** a escolha do cliente é um campo com busca, que precisa de JavaScript, e o editor também. Sem JavaScript, a tela avisa. Aberta a partir da página de um cliente, ela já vem com o cliente e funciona. Se errado: falta uma busca por formulário nesta tela.
- **A cópia do que foi digitado não some das outras abas ao sair da conta:** uma aba não alcança a memória da outra. Cada cópia guarda de quem é, e só volta para a mesma pessoa; para outra, é apagada. Se errado: acrescentar um aviso entre abas.

**Decisões que a especificação deixa em aberto**

- **Duplicar** copia cliente, título, observações, itens e descontos, com os preços **do orçamento**, e não os do catálogo de hoje. A validade fica vazia, porque a antiga quase sempre já passou. Se errado: a pessoa ajusta campo por campo.
- **Cliente arquivado não recebe orçamento novo**, nem por duplicação: a tela oferece abrir o cliente para desarquivar. Um orçamento existente continua editável. Se errado: um passo a mais para quem voltou a falar com o cliente.
- **Um item do catálogo excluído enquanto alguém edita** vira item avulso, com o que já estava na tela, e a pessoa salva de novo. Se errado: nada se perde.
- **`in_use` na resposta de clientes e itens do catálogo,** para a tela oferecer Arquivar em vez de mostrar um Excluir que sempre falha. Se errado: um campo a mais na API.
- **O histórico vem em páginas de 25,** como as outras listas, e mostra o nome de quem fez, mesmo que a pessoa já tenha saído da empresa.
- **`created_by` fica vazio se a conta da pessoa for excluída.** Com a regra dos convites (`ON DELETE CASCADE`), os orçamentos sumiriam junto. Se errado: a Etapa 6 decide sobre contas excluídas.
- **Os itens não têm identificador na API:** cada salvamento regrava a lista inteira, e a ordem é a da lista. Nada aponta para um item, porque a proposta congela uma cópia. Se errado: acrescentar o `id` depois não quebra nada.

## Foco da revisão

Cinco situações que machucam quem usa e que um teste comum deixaria passar:

1. **Digitar enquanto o salvamento está no ar, ou perder a resposta dele:** a resposta não apaga o que foi digitado depois do clique. Se a gravação deu certo e a resposta se perdeu, a cópia guardada é igual ao que está salvo, e a pessoa não vê um falso "alguém mudou antes de você". Tarefa 8.
2. **Mover ou remover um item com uma prévia a caminho:** o total que chega é o da ordem antiga, e não pode aparecer na linha errada. Tarefa 8.
3. **Desconto fixo que ficou maior que o subtotal** porque a pessoa removeu um item: o aviso aparece no campo do desconto, o resto continua editável e nada se perde. Tarefas 2 e 8.
4. **Excluir o item do catálogo, ou arquivar o cliente, enquanto outra pessoa edita o orçamento:** quem edita consegue salvar, sem erro num campo que não vê. Tarefas 4, 5 e 8.
5. **Digitar `1.500` ou `1.5` na quantidade:** o primeiro é mil e quinhentos, como em qualquer campo do sistema; o segundo é recusado com "Use vírgula: 1,5", nunca lido como 15 ou 1.500. Tarefas 6 e 8.

## Contrato de erros

Acrescenta aos do bloco 1:

| Status | `type` | Quando |
|---|---|---|
| 409 | `in-use` | Excluir cliente ou item do catálogo que está em algum orçamento, arquivado ou não |
| 409 | `budget-limit` | A empresa já tem 20.000 orçamentos |
| 409 | `customer-archived` | Duplicar um orçamento de cliente arquivado |
| 409 | `stale` | Já existe: a `revision` enviada não é a atual |
| 422 | `validation` | Campos e códigos da tabela abaixo |

| Campo | Códigos |
|---|---|
| `customer_id` | `unknown` (inexistente ou de outra empresa, sem diferença), `archived` |
| `title` · `notes` | os do bloco 1: `required`, `too_long`, `invalid_characters` |
| `valid_until` | `invalid_date` |
| `items` | `too_many`: "Use no máximo 200 itens." |
| `items.N.name` · `.description` · `.unit` | os do bloco 1 |
| `items.N.quantity` | `invalid_quantity`: "Digite uma quantidade como 1,5." |
| `items.N.unit_price` | `invalid_amount` |
| `items.N.discount` · `discount` | `invalid_discount` (fora de 0 a 100% ou casas a mais), `discount_too_large` (maior que o valor) |
| `items.N.catalog_item_id` | `unknown` |
| `items.N` · `total` | `total_too_large` (acima de R$ 999.999.999.999,99) |

`N` conta do zero, como no JSON. A tela mostra "item 1" para `items.0`.

---

### Task 1: Tabelas, permissão e peças compartilhadas

**Files:**
- Create: `database/migrations/20261225000001_budgets.up.sql` e `.down.sql`
- Modify: `apps/api/src/shared/{validation.rs,money.rs,pagination.rs}`, `modules/tenants/{role.rs,access.rs,context.rs}`
- Test: `apps/api/tests/api/budgets_schema.rs` (novo), `tests/api/{tenant_isolation.rs,tenant_context.rs,access.rs,main.rs,common/mod.rs}`

**Interfaces:**
- Produces:
  - Tabelas `budget_counters`, `budgets` e `budget_items`, e o índice `audit_logs_entity_idx (tenant_id, entity_type, entity_id, created_at DESC)`, adiado do bloco 1
  - `Permission::BudgetsWrite` (`budgets.write`), para Dono, Administrador e Vendas, e o marcador `BudgetsWrite` em `access.rs`
  - `Quantity`, em `shared/money.rs`: `Quantity::parse(&str) -> Result<Quantity, ValidationError>`, de `0.001` a `999999999.999`; `Serialize` como texto, sem zeros à direita (`"1.5"`, `"100"`); `from_stored(Decimal)` e `amount() -> Decimal`
  - `Money::ZERO`, `Money::MAX` (`999999999999.99`) e `Money::rounded(Decimal) -> Option<Money>`: arredonda meio centavo para cima; `None` se for negativo ou passar do máximo
  - `validation::nullable`, para `deserialize_with`: campo que aceita `null` mas não pode faltar no JSON. `Option` sozinho aceitaria um `PUT` incompleto
  - Erros de listas com posição: `items.36.unit_price`. Structs aninhadas fora de listas continuam só com o próprio nome (`postal_code`)
  - `TenantTx::begin_snapshot(&PgPool, &TenantContext)` e `Authorized::snapshot(&self, &PgPool)`, com `begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY")`
  - `pagination::NoKind`, tipo sem valores: `ListQuery<NoKind>` recusa qualquer `kind`

**Colunas**

| Tabela | Coluna | Tipo e regra |
|---|---|---|
| `budget_counters` | `tenant_id` | `uuid` PK, referencia `tenants` `ON DELETE CASCADE` |
| | `last_number` | `integer NOT NULL CHECK (> 0)` |
| `budgets` | `id`, `tenant_id` | como em `customers`; `UNIQUE (tenant_id, id)` |
| | `number` | `integer NOT NULL CHECK (> 0)`; `UNIQUE (tenant_id, number)` |
| | `customer_id` | `uuid NOT NULL`; `budgets_customer_fk` composta com `tenant_id` |
| | `title` · `notes` | `text NOT NULL`, 1 a 120 · `text`, 1 a 2.000 |
| | `valid_until` | `date` |
| | `discount_kind` · `discount_value` | `percent`, `amount` ou nulo · `numeric(14,2)`; os dois nulos ou nenhum; maior que zero; percentual até 100 |
| | `subtotal`, `discount_total`, `total` | `numeric(14,2) NOT NULL DEFAULT 0`, nunca negativos; `CHECK (total = subtotal - discount_total)` |
| | `search_text` | `text COLLATE "C" NOT NULL` |
| | `archived_at`, `revision`, datas | como em `customers` |
| | `created_by` | `uuid REFERENCES users ON DELETE SET NULL` |
| `budget_items` | `id`, `tenant_id` | como nas outras |
| | `budget_id` | `uuid NOT NULL`, chave composta `ON DELETE CASCADE` |
| | `position` | `smallint NOT NULL CHECK (BETWEEN 1 AND 200)`; `UNIQUE (tenant_id, budget_id, position)`: o banco também garante os 200 itens |
| | `catalog_item_id` | `uuid`, pode ser nulo; `budget_items_catalog_fk` composta |
| | `name`, `description`, `unit` | como em `catalog_items` |
| | `quantity` | `numeric(12,3) NOT NULL CHECK (> 0)` |
| | `unit_price`, `line_total` | `numeric(14,2) NOT NULL CHECK (>= 0)` |
| | `discount_kind` · `discount_value` | mesmas regras de `budgets` |

Índices: `budgets_customer_idx (tenant_id, customer_id, number DESC)` e `budget_items_catalog_idx (tenant_id, catalog_item_id) WHERE catalog_item_id IS NOT NULL`. Servem à página do cliente e à conferência de exclusão.

As chaves para `customers` e `catalog_items` usam o padrão (`NO ACTION`), e não `RESTRICT`: as duas recusam a exclusão de um cliente com orçamento, mas `RESTRICT` também impediria excluir a empresa inteira, na Etapa 6.

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `CASES` de isolamento | De 7 para 10 tabelas: os testes gerais passam a cobrir as três |
| `MATRIX` | `budgets.write` para Dono, Administrador e Vendas |
| `access.rs` | Os mínimos sobem com as 10 rotas novas: 37 de empresa e 55 no total |
| `orcamento_so_aponta_para_a_propria_empresa` | Cliente de outra empresa, item em orçamento de outra e item do catálogo de outra falham com `23503` |
| `numero_nao_se_repete_na_empresa` | O mesmo número na empresa falha com `23505`; em outra empresa, passa |
| `banco_confere_os_valores` | Falham com `23514`: total 10 com subtotal 10 e desconto 1; total negativo; tipo de desconto sem valor e valor sem tipo; desconto 0; 100,01%; quantidade 0; posições 0 e 201 |
| `orcamento_nao_muda_de_dono` | `UPDATE` de `id`, `tenant_id`, `number` e `created_by`, qualquer `UPDATE` em `budget_items` e `DELETE` em `budget_counters` falham com `42501` |
| `excluir_a_empresa_leva_os_orcamentos` | Como dona das tabelas, apaga a empresa com cliente, item do catálogo e orçamento: nenhuma linha sobra |
| `foto_unica_do_banco` | Com `begin_snapshot` aberto, outra transação cria um cliente e confirma: a contagem da primeira não muda. Gravar nela falha com `25006` |
| `quantidade_exata` | `1` → `"1"`, `1.50` → `"1.5"`, `0.001`, `999999999.999` valem; `0`, `0.000`, `-1`, `1,5`, `1.2345`, `1e3`, `""` e 10 dígitos dão `invalid_quantity` |
| `erro_de_item_diz_a_posicao` | Lista de 3 com erro no segundo e no terceiro: `items.1.name` e `items.2.name`. `postal_code` continua sem prefixo |

- [ ] **Step 2: Escrever a migration,** com o [trecho ensaiado](#a-migration-ensaiada), e o `down`: índice da auditoria, permissões, `budget_items`, `budgets` e `budget_counters`, nesta ordem.
- [ ] **Step 3:** `api.ps1 migrate` no banco de desenvolvimento, antes de escrever as consultas.
- [ ] **Step 4: Rodar e ver falhar** (compilação 1), com os testes das Tarefas 1 a 5 já escritos.
- [ ] **Step 5: Implementar.**
- [ ] **Step 6: Rodar e ver passar** com as Tarefas 2 a 5. Provar em `app_test`, numa transação desfeita, que `down` e `up` rodam em sequência.
- [ ] **Step 7: Commit** `feat(db): orçamentos, itens e numeração`

---

### Task 2: Cálculo e prévia

**Files:**
- Create: `apps/api/src/modules/budgets/{mod.rs,calc.rs,dto.rs,routes.rs}`
- Modify: `modules/mod.rs`, `openapi.rs`
- Test: dentro de `calc.rs`, e `apps/api/tests/api/budget_preview.rs`

**Interfaces:**
- Produces:

```rust
pub enum DiscountKind { Percent, Amount }                    // "percent" | "amount"
pub struct Discount { pub kind: DiscountKind, pub value: Money }
pub struct Line { pub quantity: Quantity, pub unit_price: Money, pub discount: Option<Discount> }
pub struct Totals { pub lines: Vec<Money>, pub subtotal: Money, pub discount_total: Money, pub total: Money }
pub enum CalcError { LineTooLarge(usize), LineDiscount(usize), Discount, TooLarge }

/// Sem banco nem HTTP. Devolve todos os erros, para a tela marcar cada campo de uma vez.
pub fn totals(lines: &[Line], discount: Option<&Discount>) -> Result<Totals, Vec<CalcError>>;
```

  - `POST /v1/t/{slug}/budgets/preview` (`BudgetsWrite`) → 200. Recebe só os números: um item ainda sem nome não pode impedir a conta.

```json
{ "items": [ { "quantity": "1.5", "unit_price": "33.33",
               "discount": { "kind": "percent", "value": "10" } } ],
  "discount": null }
```
```json
{ "lines": ["45.00"], "subtotal": "45.00", "discount_total": "0.00", "total": "45.00" }
```

**Regras**

1. Bruto = quantidade × preço, arredondado. Desconto do item = percentual do bruto, arredondado, ou o valor fixo. Total do item = bruto − desconto.
2. Subtotal = soma dos totais **já arredondados**. O desconto geral segue a mesma regra sobre o subtotal.
3. Percentual: multiplica primeiro e só depois divide por 100, para arredondar uma vez só.
4. Toda conta usa as operações `checked_*`. O maior produto possível tem 26 algarismos, dentro dos 28 que o tipo garante, mas um erro aqui não pode derrubar a API.
5. Sem itens, tudo é `0.00`, e um desconto fixo é recusado com `discount_too_large`.

- [ ] **Step 1: Testes que falham**

**Itens** (`calc.rs`), feitos à mão:

| Quantidade | Preço | Desconto | Conta | Desconto | Total | O que prova |
|---:|---:|---:|---|---:|---:|---|
| 1,5 | 33,33 | — | 49,995 → 50,00 | 0,00 | 50,00 | Exemplo da especificação |
| 1,5 | 33,33 | 10% | 50,00 × 10% = 5,00 | 5,00 | 45,00 | Exemplo da especificação |
| 0,5 | 0,25 | — | 0,125 → 0,13 | 0,00 | 0,13 | Meio centavo sobe (o bancário daria 0,12) |
| 1 | 0,05 | 10% | 0,005 → 0,01 | 0,01 | 0,04 | Meio centavo do desconto também sobe |
| 0,5 | 0,01 | — | 0,005 → 0,01 | 0,00 | 0,01 | Menor valor que sobe |
| 0,001 | 0,01 | — | 0,00001 → 0,00 | 0,00 | 0,00 | Pode dar zero |
| 0,333 | 10,00 | — | 3,33 | 0,00 | 3,33 | Três casas |
| 1 | 99,99 | 33,33% | 33,326667 → 33,33 | 33,33 | 66,66 | Percentual quebrado |
| 3 | 19,90 | 100% | 59,70 | 59,70 | 0,00 | Desconto total |
| 2 | 19,90 | R$ 4,90 | 39,80 − 4,90 | 4,90 | 34,90 | Valor fixo |
| 2 | 10,00 | R$ 20,00 | 20,00 − 20,00 | 20,00 | 0,00 | Fixo igual ao bruto |
| 2 | 10,00 | R$ 20,01 | — | — | recusa | `LineDiscount` |
| 5 | 0,00 | — | 0,00 | 0,00 | 0,00 | Item de cortesia |
| 1 | 999.999.999.999,99 | — | igual | 0,00 | 999.999.999.999,99 | Máximo exato |
| 1,001 | 999.999.999.999,99 | — | 1.000.999.999.999,99 | — | recusa | `LineTooLarge` |
| 2 | 500.000.000.000,00 | 50% | 1.000.000.000.000,00 | — | recusa | O teto vale antes do desconto |
| 999.999.999,999 | 999.999.999.999,99 | — | 21 algarismos antes da vírgula | — | recusa | Os dois máximos juntos não causam pânico |

**Orçamento inteiro:**

| Itens | Desconto geral | Subtotal | Desconto | Total |
|---|---:|---:|---:|---:|
| nenhum | — | 0,00 | 0,00 | 0,00 |
| 45,00 + 34,90 + 0,13 | — | 80,03 | 0,00 | 80,03 |
| os mesmos | 7,5% (6,00225) | 80,03 | 6,00 | 74,03 |
| os mesmos | 12,5% (10,00375) | 80,03 | 10,00 | 70,03 |
| os mesmos | 100% | 80,03 | 80,03 | 0,00 |
| os mesmos | R$ 80,03 | 80,03 | 80,03 | 0,00 |
| os mesmos | R$ 80,04 | recusa: `Discount` | | |
| 1 × 80,20 | 2,5% (2,005) | 80,20 | 2,01 | 78,19 |
| 3 vezes 0,5 × 0,25 | — | 0,39 | 0,00 | 0,39 |
| 200 × R$ 0,01 | — | 2,00 | 0,00 | 2,00 |
| 200 × R$ 4.999.999.999,99 | — | 999.999.999.998,00 | 0,00 | 999.999.999.998,00 |
| 200 × R$ 5.000.000.000,00 | — | recusa: `TooLarge` | | |
| 2 × R$ 600.000.000.000,00 | 50% | recusa: `TooLarge` | | |

A linha dos três itens de 0,125 dá 0,39, a soma do que a pessoa vê em cada um, e não 0,38, que seria a soma antes de arredondar.

| Teste | Verificação |
|---|---|
| `contas_batem_com_inteiros` | 10.000 orçamentos sorteados com semente fixa, por um gerador de poucas linhas no próprio teste, porque a especificação não quer bibliotecas novas. Compara com a mesma conta feita em centavos inteiros (`i128`): `(milésimos × centavos + 500) / 1000` e `(base × centésimos de % + 5000) / 10000`. Total nunca negativo, e a soma das linhas igual ao subtotal |
| `varios_erros_de_uma_vez` | Item 0 com desconto grande e item 2 acima do teto: os dois voltam |
| `previa_calcula_sem_gravar` | O exemplo acima; nenhuma linha em `budgets`, nenhum número gasto e nenhuma auditoria |
| `previa_recusa_e_diz_onde` | `33.335` → `items.0.unit_price` `invalid_amount`; `0` → `items.0.quantity` `invalid_quantity`; `100.01`% e `12.345`% → `items.0.discount` `invalid_discount`; fixo maior → `discount_too_large`; 201 itens → `items` `too_many`; número sem aspas no JSON → 422 |
| `previa_aceita_duzentos_itens` | 200 itens dão 200 linhas, na ordem enviada |

- [ ] **Step 2: Implementar.** As regras de `Discount` são conferidas por uma função no campo que o contém, para o erro sair em `items.0.discount`, e não em `items.0.value`.
- [ ] **Step 3: Rodar e ver passar** `budgets::calc` e `budget_preview::`.
- [ ] **Step 4: Commit** `feat(api): cálculo e prévia de orçamentos`

---

### Task 3: Criar, ver e listar orçamentos

**Files:**
- Create: `apps/api/src/modules/budgets/{service.rs,repo.rs}`
- Modify: `modules/budgets/{routes.rs,dto.rs}`, `modules/customers/{mod.rs,repo.rs}`, `shared/error.rs`
- Test: `apps/api/tests/api/budgets.rs`

**Interfaces:**
- Consumes: Tarefas 1 e 2; `Authorized`, `Page<T>`, `ListQuery<K>`, `audit::record`
- Produces:
  - `POST /v1/t/{slug}/budgets` `{ "customer_id", "title" }` (`BudgetsWrite`) → 201 `BudgetDetails`, sem itens
  - `GET …/budgets/{id}` (`Member`) → `BudgetDetails`
  - `GET …/budgets?q&customer&archived&page` (`Member`) → `Page<BudgetSummary>`. `customer` malformado dá 422; de outra empresa, lista vazia
  - `BudgetSummary { id, number, title, customer: CustomerRef, total, valid_until, archived, created_at }`
  - `CustomerRef { id, name, archived }`
  - `customers::repo::reference(&mut TenantTx, Uuid) -> Result<Option<CustomerRef>, AppError>`, com `FOR KEY SHARE`: o cliente não é excluído enquanto o orçamento nasce
  - `repo::next_number(&mut TenantTx) -> Result<i32, AppError>`:

```sql
INSERT INTO budget_counters (tenant_id, last_number) VALUES ($1, 1)
ON CONFLICT (tenant_id) DO UPDATE SET last_number = budget_counters.last_number + 1
RETURNING last_number
```

  - `AppError::{BudgetLimit, CustomerArchived, InUse}`
  - `BudgetDetails`:

```json
{
  "id": "…", "number": 12, "title": "Reforma da loja",
  "customer": { "id": "…", "name": "Ótica Central", "archived": false },
  "notes": null, "valid_until": "2027-01-31",
  "discount": { "kind": "percent", "value": "7.50" },
  "items": [
    { "catalog_item_id": null, "name": "Instalação", "description": null, "unit": "hora",
      "quantity": "1.5", "unit_price": "33.33",
      "discount": { "kind": "percent", "value": "10.00" }, "total": "45.00" }
  ],
  "subtotal": "45.00", "discount_total": "3.38", "total": "41.62",
  "revision": 2, "archived": false, "created_at": "…", "updated_at": "…"
}
```

(45,00 × 7,5% = 3,375 → 3,38.)

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `cria_e_le_de_volta` | Número 1, sem itens, tudo `0.00`, `revision` 1; auditoria `budget.created` com `{"number": 1}` e nada mais; nenhum identificador de pessoa ou empresa na resposta |
| `numeros_crescem_e_nao_voltam` | 1, 2 e 3; excluído o 3, o próximo é 4. Outra empresa começa em 1 |
| `dois_ao_mesmo_tempo` | Com o contador preso de propósito e os dois pedidos esperando: 2 e 3, os dois 201 |
| `os_dois_primeiros_da_empresa` | O mesmo sem contador ainda: uma transação o insere, os dois param nela, e ela é desfeita. Resultado 1 e 2, nunca 500 |
| `recusa_nao_gasta_numero` | Título vazio e cliente inexistente dão 422; o orçamento seguinte continua a sequência |
| `cliente_de_outra_empresa` | `customer_id` `unknown`, igual ao de um que não existe. Arquivado: `archived` |
| `cliente_excluido_enquanto_se_cria` | Exclusão do cliente presa no meio: o orçamento recebe 422 `unknown`, nunca 500 |
| `busca_e_filtros` | Acha por título sem acento, nome e CPF do cliente. Mudar o nome do cliente muda o resultado. `customer=` traz só os dele; `archived=true`, só os arquivados; `%` é texto comum; `kind=x` dá 422 |
| `numero_exato_vem_primeiro` | Com orçamentos 1 a 12 e um cliente com `12` no telefone, `q=12` traz o 12 em primeiro; `#12` e `nº 12` também |
| `lista_do_mais_novo` | 26 orçamentos em 2 páginas, do 26 ao 1; página 99 → 2 |
| `orcamento_de_outra_empresa_nao_existe` | Todas as rotas com `{id}` alheio dão 404, e o mesmo pedido na própria empresa funciona |
| `limite_de_orcamentos` | Com 19.999 inseridos direto no banco, um dá 201 e o seguinte 409 `budget-limit`. O teste apaga as linhas no fim |
| `leitura_ve_mas_nao_muda` | Função Leitura: os `GET` dão 200, e as sete rotas de escrita, 403 |

- [ ] **Step 2: Implementar.** Ordem fixa das travas, para dois pedidos nunca esperarem um pelo outro: orçamento, cliente, itens do catálogo e, por último, o contador. Leituras com `snapshot`. A lista faz junção com `customers`, filtra pelas duas colunas de busca e ordena por `(b.number = $exato) DESC NULLS LAST, b.number DESC`.
- [ ] **Step 3: Rodar e ver passar** `budgets::` e `access::`.
- [ ] **Step 4: Commit** `feat(api): criar, ver e listar orçamentos`

---

### Task 4: Editar, duplicar, arquivar, excluir e histórico

**Files:**
- Modify: `modules/budgets/{routes.rs,service.rs,repo.rs,dto.rs}`, `modules/catalog/{mod.rs,repo.rs}`
- Test: `apps/api/tests/api/{budget_changes.rs,budget_history.rs}`

**Interfaces:**
- Produces:
  - `PUT …/budgets/{id}` (`BudgetsWrite`) → 200 `BudgetDetails`. O corpo segue o formato do bloco 1, com os dados dentro de um campo:

```json
{
  "revision": 1,
  "budget": {
    "customer_id": "…", "title": "Reforma da loja", "notes": null, "valid_until": "2027-01-31",
    "discount": null,
    "items": [
      { "catalog_item_id": null, "name": "Instalação", "description": null, "unit": "hora",
        "quantity": "1.5", "unit_price": "33.33", "discount": null }
    ]
  }
}
```

  - `POST …/{id}/duplicate` → 201 `BudgetDetails` · `POST …/{id}/archive` e `…/restore` → 204 · `DELETE …/{id}` → 204
  - `GET …/{id}/history?page` (`Member`) → `Page<HistoryEvent>`, do mais novo para o mais antigo
  - `HistoryEvent { action, by, at, fields, total, copied_from }`: `action` é `created`, `updated`, `archived` ou `restored`; `by` é o nome, ou `null` se a conta não existe mais; `total` é `{ from, to }` ou `null`
  - `repo::lock(&mut TenantTx, Uuid) -> Result<Option<BudgetRow>, AppError>`, com `FOR UPDATE`, que o bloco 3 usa para enviar a proposta
  - `repo::replace_items`: um `DELETE` e um `INSERT … SELECT … FROM UNNEST(…)`, em vez de 200 inserções
  - `catalog::repo::missing(&mut TenantTx, &[Uuid]) -> Result<Vec<Uuid>, AppError>`: os que não existem na empresa. Prende os outros com `FOR KEY SHARE`
  - `service::copy_of(content: &BudgetData) -> BudgetData`: parte de um **conteúdo**, e não de um `id`, para o bloco 3 duplicar a partir do conteúdo aprovado

**Regras da edição**

1. Prender o orçamento e comparar a `revision`. Diferente: 409 `stale`, sem mudar nada.
2. Cliente diferente do atual: precisa existir e não estar arquivado. O mesmo cliente passa, mesmo arquivado.
3. Cada `catalog_item_id` precisa existir na empresa, arquivado ou não. A API não compara o preço com o do catálogo: a cópia pertence ao orçamento.
4. Calcular com `calc::totals`, gravar orçamento e itens e subir a `revision`. Sem diferença nenhuma, nada é gravado nem auditado.
5. Auditoria `budget.updated`: `{"fields": ["items", "discount"], "total": {"from": "45.00", "to": "74.03"}}`. `total` só aparece se mudou.

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `salva_itens_na_ordem` | 3 itens voltam na ordem enviada, com totais 45,00, 34,90 e 0,13; com 7,5% de desconto geral, total 74,03; `revision` 2 |
| `previa_e_gravado_sao_iguais` | Para cada linha das tabelas da Tarefa 2 que não é recusa, a prévia, o `PUT` e o `GET` seguinte trazem os mesmos valores |
| `o_que_a_previa_recusa_o_salvamento_tambem` | Cada linha de recusa dá, nos dois, os mesmos campos e códigos, e nada é gravado |
| `mudar_o_catalogo_nao_muda_o_orcamento` | Item vindo do catálogo a 10,00; o catálogo muda preço, nome e unidade, e depois é arquivado. O orçamento continua igual e pode ser salvo |
| `vendas_muda_o_preco_so_no_orcamento` | Vendas salva o item por 8,00; o catálogo continua em 10,00 |
| `item_de_outra_empresa` | `items.0.catalog_item_id` `unknown`, igual a um que não existe |
| `item_excluido_do_catalogo_no_meio` | O item do catálogo some antes de salvar: 422 no campo dele. Reenviado com `catalog_item_id` nulo, dá 200 |
| `salvar_sem_mudar_nada` | 200, `revision` igual, nenhuma auditoria. `"10"` e `"10.00"` são o mesmo desconto; `"0"` é o mesmo que `null` |
| `revisao_antiga_e_recusada` | 409 `stale`; orçamento e itens intactos |
| `duas_edicoes_ao_mesmo_tempo` | Com a linha presa: uma dá 200 e a outra 409, e os itens são todos da mesma edição |
| `leitura_nao_mistura_edicoes` | Uma transação de teste prende a tabela de itens. O `GET` lê o orçamento e para nos itens; a transação então troca total e itens e confirma. O `GET` responde a versão antiga inteira, e o seguinte, a nova |
| `trocar_o_cliente` | Passa; para um arquivado, `customer_id` `archived`; com o cliente atual arquivado, mudar só o título passa |
| `validade` | `2027-02-29` dá `invalid_date`; `2020-01-01` passa |
| `o_maior_orcamento_cabe` | 200 itens com nome, descrição e unidade no limite, só com emojis (uns 560 KB): 200 |
| `campo_esquecido_e_recusado` | Sem `discount` ou sem `catalog_item_id` no JSON dá 422 |
| `duplicar` | Número novo, `revision` 1, mesmos itens, descontos, observações e total; validade vazia; original intacto. Depois de o catálogo mudar, a cópia mantém os preços do orçamento. Auditoria `budget.created` com `{"number": 2, "copied_from": 1, "total": "74.03"}` |
| `duplicar_com_cliente_arquivado` | 409 `customer-archived`, e nenhum número é gasto |
| `duplicar_respeita_o_limite` | Com 20.000, dá 409 `budget-limit` |
| `arquivar_e_desarquivar` | Some da lista, aparece com `archived=true` e volta; `revision` igual; repetir dá 204 sem nova auditoria |
| `excluir_leva_os_itens` | 204, depois 404; auditoria `budget.deleted` com `{"number": 1, "total": "74.03"}` |
| `orcamento_e_auditoria_andam_juntos` | Com a auditoria quebrada, criar, salvar, duplicar, arquivar e excluir dão 500, e nada muda, nem o contador |
| `historico_conta_o_que_houve` | Criado, editado (campos e total antes e depois), arquivado e desarquivado, do mais novo ao mais antigo, com o nome de quem fez. Quem saiu da empresa continua com nome |
| `historico_so_do_orcamento` | Não traz eventos de outro orçamento, de clientes nem recusas de acesso; nunca traz endereço de rede ou navegador. Orçamento excluído dá 404 |

- [ ] **Step 2: Implementar.**
- [ ] **Step 3: Rodar e ver passar** `budget_changes::` e `budget_history::`.
- [ ] **Step 4: Commit** `feat(api): edição, duplicação e histórico de orçamentos`

---

### Task 5: Cliente ou item com orçamento não se exclui

**A regra** (seções 4.1 e 4.2): um cliente que já apareceu num orçamento, ou um item do catálogo que está em algum, só pode ser arquivado. Vale também para orçamentos arquivados. Quem garante é o banco, pelas chaves da Tarefa 1; a API só traduz o erro. Excluído o último orçamento, o cadastro volta a poder ser excluído.

**Files:**
- Modify: `modules/customers/{service.rs,repo.rs,dto.rs,routes.rs}`, `modules/catalog/{service.rs,repo.rs,dto.rs,routes.rs}`, `docs/api/openapi.json`, `apps/web/src/lib/api/schema.d.ts`
- Test: `apps/api/tests/api/{customer_changes.rs,catalog.rs}`

**O que muda no bloco 1**

| Onde | Hoje | Passa a ser |
|---|---|---|
| `DELETE /customers/{id}` | 204 ou 404 | Ganha 409 `in-use`, quando o banco recusa por `budgets_customer_fk` |
| `DELETE /catalog/{id}` | 204 ou 404 | Ganha 409 `in-use`, por `budget_items_catalog_fk` |
| `CustomerDetails` e `CatalogItem` | — | Ganham `in_use: bool`, lido com `EXISTS` nos índices novos |
| Contatos, `POST`, `PUT`, `/archive` e `/restore` | — | Não mudam |
| `excluir_leva_os_contatos` e `excluir_item` | Provam que excluir funciona | Continuam valendo, para quem não tem orçamento |
| `cria_e_le_de_volta`, nos dois módulos | Conferem os campos | Conferem também `in_use: false` |
| Telas | Diálogo de excluir sugere arquivar | Tarefa 7 |

**Interfaces:**
- Produces: `AppError::InUse` → 409 `in-use`, "Este cadastro está em um orçamento. Arquive em vez de excluir". `AppError::violates` já serve: o PostgreSQL informa o nome da chave, como faz com o índice

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `cliente_com_orcamento_nao_se_exclui` | 409 `in-use`; cliente, contatos e orçamento intactos; nenhuma auditoria; `in_use: true`. Arquivar dá 204. Com o orçamento arquivado, continua 409. Excluído o orçamento, dá 204 |
| `item_em_orcamento_nao_se_exclui` | O mesmo para o catálogo. Um item com o mesmo nome, digitado à mão no orçamento, não conta |
| `tirar_o_item_do_orcamento_libera` | Salvar o orçamento sem o item: `in_use: false`, e excluir dá 204 |
| `excluir_cliente_enquanto_nasce_o_orcamento` | Com a criação do orçamento presa antes de confirmar, a exclusão espera e recebe 409, nunca 500 |
| `orcamento_de_outra_empresa_nao_conta` | Um orçamento em outra empresa não muda `in_use` |

- [ ] **Step 2: Implementar.** O erro `23503` desfaz a transação, então nada mais é lido nela.
- [ ] **Step 3: Rodar e ver passar** a suíte completa da API e `api.ps1 check`.
- [ ] **Step 4: Gerar o contrato:** `api.ps1 prepare`, `api.ps1 openapi` e `npx --yes pnpm@12.30.1 --filter web run api:types`.
- [ ] **Step 5: Commit** `feat(api): cadastro com orçamento só pode ser arquivado`

---

### Task 6: Peças das telas

**Files:**
- Create: `apps/web/src/lib/api/browser.ts`, `lib/utils/{latest.ts,decimal.ts,tab-draft.ts}`, `lib/schemas/budget.ts`, `lib/components/ui/combobox/{SearchCombobox.svelte,index.ts}`, `lib/components/ui/decimal-input/{DecimalInput.svelte,index.ts}`, `lib/features/budgets/{CustomerPicker.svelte,CatalogPicker.svelte}`
- Modify: `lib/server/api/problem.ts`, `lib/features/tenants/{nav.ts,roles.ts}`, `lib/features/account/UserMenu.svelte`, `lib/utils/format.ts`, `compose.yaml`, `playwright.accounts.config.ts`
- Test: um `*.spec.ts` por peça

**Interfaces:**
- Produces:
  - `callApi<T>(path, init?) -> Promise<ApiResult<T>>` em `browser.ts`: chama `/api/v1/…` e devolve `{ ok: true, data }` ou `{ ok: false, reason: 'signed-out' | 'refused' | 'unavailable', status, problem? }`. Nunca lança erro, nem sem internet
  - `latest(run, 300)`: espera, cancela o pedido anterior (`AbortController`) e só entrega a última resposta
  - `parseQuantity(text) -> string | null` e `formatQuantity(decimal)`; `parsePercent(text)`. Vírgula é decimal, e ponto só separa milhar em grupos de 3, como em dinheiro
  - `tabDraft<T>(key, owner)`: `read()`, `write(value)` e `clear()` em `sessionStorage`, sem erro se o navegador recusar; `clearTabDrafts()` apaga todos. `owner` é o e-mail da conta, que já aparece na página
  - `SearchCombobox { label, search, onselect, … }`: campo com busca na API, com estados de carregando, vazio, erro e "Mostrando 25 de 300. Continue digitando"
  - `budgetSchema` com itens; `toBudgetBody(data)`; `itemErrors(problem)`: de `items.36.unit_price` para a linha e o campo
  - `BODY_SIZE_LIMIT=1M` no serviço do site

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `parseQuantity` | `1,5` → `1.5`; `1.500` → `1500`; `1.234,567` → `1234.567`; `0,001` vale. `1.5`, `1,2345`, `0`, `-1`, `1e3` e vazio são recusados. A mensagem de `1.5` diz "Use vírgula: 1,5" |
| `formatQuantity` | `1.5` → `1,5`; `1500` → `1.500`; `100` → `100` |
| `parsePercent` | `7,5` e `7,5%` → `7.50`; `100` vale; `100,01` e `12,345` não |
| `DecimalInput` | Formata ao sair, só mostra o erro ao sair e avisa o leitor de tela |
| `latest` | 5 teclas em 200 ms viram um pedido; resposta velha que chega depois é ignorada; cancelar não vira erro |
| `callApi` | 401 vira `signed-out`, sem mudar de página; sem internet, `unavailable`; 429 traz quanto esperar |
| `tabDraft` | Só devolve ao mesmo dono, e a cópia de outro é apagada; conteúdo estragado é ignorado; `sessionStorage` cheio não quebra a tela |
| `UserMenu` | "Sair" apaga as cópias antes de enviar |
| `SearchCombobox` | Setas, Enter e Esc; o nome é lido; o resultado antigo não substitui o novo; 375 px com nome de 120 letras |
| `itemErrors` | `items.10.name` vem depois de `items.2.name`; erro sem linha vai para o topo |
| `readProblem` | `in-use`, `budget-limit` e `customer-archived` têm texto próprio |
| `tenantNav` | Orçamentos depois de Catálogo, para todas as funções |

- [ ] **Step 2: Rodar e ver falhar.** `vitest --run <arquivos>`
- [ ] **Step 3: Implementar.** O texto de Vendas em `ROLE_HINT` passa a "Cuida dos clientes e dos orçamentos, e usa o catálogo, sem mudar os preços dele. Não vê a lista de membros."
- [ ] **Step 4: Rodar e ver passar,** com `check` e `lint`.
- [ ] **Step 5: Commit** `feat(web): peças para orçamentos`

---

### Task 7: Lista, início do orçamento e página do cliente

**Files:**
- Create: `routes/(app)/t/[slug=slug]/orcamentos/{+page.server.ts,+page.svelte}`, `orcamentos/novo/…`, `lib/features/budgets/BudgetTable.svelte`
- Modify: `clientes/[id]/…`, `catalogo/[id]/…`, `t/[slug=slug]/+page.svelte`, `lib/features/records/{ListFilters.svelte,list-query.ts}`, `scripts/report-bundle.ts`
- Test: um `*.spec.ts` por página e componente

**Interfaces:**
- Consumes: Tarefas 5 e 6
- Produces: `/orcamentos?busca&cliente&arquivados&pagina` e `/orcamentos/novo?cliente=<id>`. `ListFilters` passa a aceitar uma lista sem tipos

- [ ] **Step 1: Testes que falham**

| Peça | Verificação |
|---|---|
| `/orcamentos` | Número, título, cliente, data e total em reais, alinhado à direita. No celular, título e total, com o resto embaixo. Vazia: "Novo orçamento". Busca sem resultado: diz o que foi buscado. Filtrada por cliente, mostra o nome dele e como tirar o filtro. Funciona sem JavaScript |
| `/orcamentos/novo` | Sem permissão, 403. Escolhe o cliente e digita o título; abre o editor ao salvar. Vinda de um cliente, já o traz escolhido |
| Cliente novo ali mesmo | Sem resultado, oferece "Cadastrar *nome*", com Pessoa ou Empresa. Se o cliente foi criado e o orçamento falhou, tentar de novo **usa o mesmo cliente**, sem criar outro igual |
| Sem JavaScript | `/novo` avisa que precisa dele, e com `?cliente=` funciona |
| `/clientes/[id]` | Os 25 orçamentos mais novos, com link para todos e para os arquivados. "Novo orçamento" para quem pode e se o cliente não estiver arquivado |
| Excluir cliente ou item | Com `in_use`, "Excluir" dá lugar a "Já está em um orçamento, então só pode ser arquivado". Se o orçamento nasceu depois de a página abrir, o 409 mostra o mesmo texto, com o botão de arquivar |
| Início | "Novo orçamento" para quem pode |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.**
- [ ] **Step 4: Rodar e ver passar,** com `check` e `lint`.
- [ ] **Step 5: Commit** `feat(web): lista e início de orçamentos`

---

### Task 8: Editor de orçamento

**Files:**
- Create: `routes/(app)/t/[slug=slug]/orcamentos/[id]/{+page.server.ts,+page.svelte}`, `lib/features/budgets/{editor.svelte.ts,BudgetEditor.svelte,ItemRow.svelte,BudgetTotals.svelte,BudgetView.svelte,BudgetHistory.svelte,LeaveDialog.svelte}`
- Modify: `scripts/report-bundle.ts`
- Test: um `*.spec.ts` por componente, e `editor.spec.ts` para as regras sem tela

**Interfaces:**
- Consumes: Tarefas 4 e 6
- Produces:
  - `createEditor(saved: BudgetDetails, owner: string)`: `rows` (cada linha com uma chave própria do navegador), `dirty`, `totals`, `errors`, `add`, `move`, `remove`, `save` e `discard`
  - Actions da página: `duplicar`, `arquivar`, `desarquivar` e `excluir`

**Comportamento**

- **Prévia:** só pedida quando todos os números da tela valem. Enquanto um está incompleto, os totais ficam esmaecidos, com "Complete o item 3 para atualizar o total". Cada pedido leva as chaves das linhas, e o total volta para a chave, nunca para a posição.
- **Salvar:** guarda o que foi enviado. Na volta, a `revision` nova passa a valer, e só o que mudou **depois** do clique continua pendente.
- **Cópia na aba:** gravada 300 ms depois de cada mudança, e na hora em que a página é escondida. Ao abrir: igual ao que está salvo, é apagada em silêncio; diferente, volta para a tela com "Recuperamos o que você não tinha salvado" e o botão "Descartar". Se a `revision` da cópia for antiga, aparece também o aviso de edição simultânea.
- **Sair da página** com mudanças pergunta antes e diz que o que foi digitado fica guardado naquela aba. O link de entrar de novo não pergunta.

- [ ] **Step 1: Testes que falham**

| Peça | Verificação |
|---|---|
| Itens | Do catálogo, copia nome, descrição, unidade e preço, com quantidade 1. Avulso começa em "un". Com 200, "Adicionar" dá lugar a uma explicação |
| Reordenar | Botões "Subir *item*" e "Descer *item*"; o foco acompanha a linha, e o leitor de tela ouve a nova posição. O primeiro não sobe e o último não desce |
| Remover | O foco vai para a linha seguinte ou, sem nenhuma, para "Adicionar item" |
| Totais | Vêm só da API: 45,00, 34,90 e 0,13 com 7,5% mostram R$ 80,03, R$ 6,00 e R$ 74,03. Prévia fora do ar não impede salvar |
| Resposta atrasada | Mover o item 1 para baixo com a prévia no ar: cada total aparece na linha certa ou em nenhuma |
| Desconto maior que o subtotal | Desconto fixo de R$ 50,00 e um item removido: erro no campo do desconto, e os itens continuam na tela |
| Salvar | Digitar durante o envio mantém o texto e a pendência. Clique duplo envia uma vez |
| Erro num item | Leva até a linha, abre a mensagem no campo e diz "item 37" |
| Item que saiu do catálogo | Vira avulso, com a explicação, e salvar de novo funciona |
| Edição simultânea | Mostra o que está salvo de diferente ("Itens: 3 itens, R$ 450,00"), mantém o que foi digitado, e salvar de novo substitui |
| Sessão vencida | O aviso leva a entrar de novo; ao voltar, tudo está na tela. Com outra conta, nada volta |
| Resposta perdida | Gravou, mas a resposta não chegou: ao recarregar, não há aviso falso |
| Observações | Dizem "Vão aparecer no PDF do orçamento", ao contrário das do cliente, que só a equipe vê |
| Validade | Data passada mostra um aviso, sem impedir de salvar |
| Duplicar | Desativado com mudanças pendentes: "Salve antes de duplicar". Abre o orçamento novo |
| Excluir | Diz que o número não será usado de novo. Volta para a lista com a confirmação |
| Leitura, ou sem JavaScript | Itens e totais só para ler. Sem JavaScript, quem poderia editar lê o aviso |
| Histórico | "Ana mudou itens e desconto. Total de R$ 45,00 para R$ 74,03", com data e hora de São Paulo |
| 375 px | Itens empilhados, com 120 letras sem espaço e o maior valor possível, sem rolagem horizontal |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.** Os dados da página recarregam depois de cada ação; o editor só os lê ao nascer e ao trocar de orçamento, para uma ação não apagar o que está sendo digitado.
- [ ] **Step 4: Rodar e ver passar** a suíte completa do Vitest, `check` e `lint`.
- [ ] **Step 5: Commit** `feat(web): editor de orçamentos`

---

### Task 9: Ponta a ponta

**Files:**
- Create: `apps/web/tests/accounts/budgets.e2e.ts`
- Modify: `tests/accounts/{helpers.ts,a11y.e2e.ts,customers.e2e.ts,catalog.e2e.ts}`

- [ ] **Step 1: Cenários**

| Cenário | Verificação |
|---|---|
| Vida de um orçamento | Cliente criado ali mesmo, item do catálogo, item avulso, descontos, salvar, recarregar, duplicar, arquivar, desarquivar e excluir. O total é R$ 74,03 na tela, na lista e na página do cliente |
| Catálogo muda depois | O preço muda no catálogo, e o orçamento continua igual |
| Recarregar no meio | Digitar, recarregar e confirmar a saída: tudo volta. Descartar traz o que está salvo |
| Sessão vencida | A sessão é encerrada em outro navegador; salvar pede para entrar, e tudo volta e é salvo |
| Outra conta na mesma aba | Nada do que a primeira pessoa digitou aparece |
| Duas pessoas editando | A segunda lê o que mudou, não perde nada e consegue salvar |
| Só teclado | Do "Novo orçamento" ao total: escolher cliente e item, digitar, reordenar, remover e salvar |
| 200 itens | Salvar e abrir; digitar numa linha responde sem travar |
| Funções | Vendas faz tudo; Leitura só lê; `/novo` aberto direto dá 403 |
| Outra empresa | O endereço de um orçamento com o `slug` de outra empresa da mesma pessoa dá "Página não encontrada" |
| Excluir com orçamento | Cliente e item com orçamento só oferecem arquivar |
| Sem JavaScript | Lista, busca, página para ler e os avisos |
| Celular | Todo o caminho a 375 px, sem rolagem horizontal |
| Acessibilidade | axe em todas as telas novas (cheias, vazias, com erro, com conflito, com o campo de busca aberto): 2 temas, 1280 e 375 px |

- [ ] **Step 2: Rodar** as duas suítes do Playwright, uma depois da outra, até passar.
- [ ] **Step 3: Quebrar de propósito, uma por vez, e ver um teste falhar:** a policy de cada uma das 3 tabelas; as chaves compostas de cliente e de item do catálogo; o arredondamento, trocado pelo bancário; o teto; a comparação da `revision`; a trava da edição; o contador, trocado por `max(number) + 1`; a foto única da leitura; `budgets.write` em cada rota de escrita; a tradução para `in-use`; o dono da cópia guardada na aba; e a chave da linha na prévia, trocada pela posição.
- [ ] **Step 4: Commit** `test(web): orçamentos de ponta a ponta`

---

### Task 10: Medição, documentação e revisão

**Files:**
- Modify: `docs/security/{security-architecture,threat-model,security-checklist,security-test-results}.md`, `docs/specs/etapa-5-modulos-comerciais.md` (marcar os 8 critérios, com o teste de cada um), `docs/architecture/modelo-de-dados.md`, `README.md`
- Create: `docs/planning/etapa-5-bloco-2-decisoes-e-pendencias.md`

- [ ] **Step 1: Medir**, numa transação desfeita, com 10 mil clientes, 20 mil orçamentos e 100 mil itens: contagem, primeira e última página, busca, filtro por cliente e histórico, todos em até 50 ms no banco. Na API, a prévia de 200 itens em até 50 ms. Medir também o JavaScript inicial das telas novas e o tempo de resposta ao digitar com 200 itens.
- [ ] **Step 2: Revisão independente** do intervalo de commits, com o "Foco da revisão" deste plano. A da API começa assim que a Tarefa 5 termina; a do site, depois da Tarefa 8. Corrigir o que for importante, cada item com teste que falha antes; o resto vai para as pendências.
- [ ] **Step 3: Suítes completas** da API e do site, uma por vez, e `api.ps1 check`.
- [ ] **Step 4: Commit** `docs: resultados do bloco 2 da Etapa 5`
- [ ] **Step 5:** subir a API e o site de novo para a pessoa testar.

---

## Ensaio no banco

Rodado em 2026-12-25 em `app_test`, como `app_user`, numa transação desfeita no fim. Não sobrou nada no banco.

| Pergunta | Resultado |
|---|---|
| O contador com `ON CONFLICT` funciona com RLS `FORCE`? | Sim: 1, 2, 3. O contador de outra empresa é recusado, e apagar o próprio também |
| As chaves compostas barram cliente e item de outra empresa? | Sim, as duas |
| Os `CHECK` de desconto e de total recusam o que devem, mesmo com nulos? | Sim, os seis casos |
| Número, autor e empresa do orçamento podem mudar? | Não: sem permissão |
| Cliente ou item com orçamento pode ser excluído? | Não: as duas chaves recusam |
| Uma empresa vê orçamentos de outra? | Não |
| Excluir a conta de quem criou apaga o orçamento? | Não: ele fica, sem autor |
| Excluir a empresa inteira funciona com as chaves `NO ACTION`? | Sim |
| `set_config` funciona numa transação só de leitura? | Sim, e gravar nela falha |

Tempos no banco, com 10 mil clientes, 20 mil orçamentos, 100 mil itens e 100 mil eventos. A meta é 50 ms.

| Consulta | Tempo |
|---|---:|
| Contagem com busca | 29 ms |
| Primeira página com busca | 30 ms |
| Primeira página sem busca | 0,2 ms |
| Última página sem busca | 33 ms |
| Orçamentos de um cliente | 0,1 ms |
| Histórico, por `audit_logs_entity_idx` | 0,2 ms |
| Item do catálogo em uso, por `budget_items_catalog_idx` | 0,2 ms |

O ensaio **não** alcança o que pede duas conexões ao mesmo tempo: dois números pedidos juntos, a exclusão do cliente enquanto o orçamento nasce e a leitura no meio de um salvamento. Esses casos têm teste nas Tarefas 3, 4 e 5.

### A migration ensaiada

```sql
CREATE TABLE budget_counters (
  tenant_id uuid PRIMARY KEY REFERENCES tenants ON DELETE CASCADE,
  last_number integer NOT NULL CHECK (last_number > 0)
);

CREATE TABLE budgets (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  number integer NOT NULL CHECK (number > 0),
  customer_id uuid NOT NULL,
  title text NOT NULL CHECK (char_length(title) BETWEEN 1 AND 120),
  notes text CHECK (char_length(notes) BETWEEN 1 AND 2000),
  valid_until date,
  discount_kind text CHECK (discount_kind IN ('percent', 'amount')),
  discount_value numeric(14, 2),
  subtotal numeric(14, 2) NOT NULL DEFAULT 0 CHECK (subtotal >= 0),
  discount_total numeric(14, 2) NOT NULL DEFAULT 0 CHECK (discount_total >= 0),
  total numeric(14, 2) NOT NULL DEFAULT 0 CHECK (total >= 0),
  search_text text COLLATE "C" NOT NULL,
  archived_at timestamptz,
  created_by uuid REFERENCES users ON DELETE SET NULL,
  revision integer NOT NULL DEFAULT 1,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (total = subtotal - discount_total),
  CHECK ((discount_kind IS NULL) = (discount_value IS NULL)),
  CHECK (discount_value > 0 AND (discount_kind <> 'percent' OR discount_value <= 100)),
  UNIQUE (tenant_id, id),
  UNIQUE (tenant_id, number),
  CONSTRAINT budgets_customer_fk
    FOREIGN KEY (tenant_id, customer_id) REFERENCES customers (tenant_id, id)
);
CREATE INDEX budgets_customer_idx ON budgets (tenant_id, customer_id, number DESC);

CREATE TABLE budget_items (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  budget_id uuid NOT NULL,
  position smallint NOT NULL CHECK (position BETWEEN 1 AND 200),
  catalog_item_id uuid,
  name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
  description text CHECK (char_length(description) BETWEEN 1 AND 500),
  unit text NOT NULL CHECK (char_length(unit) BETWEEN 1 AND 12),
  quantity numeric(12, 3) NOT NULL CHECK (quantity > 0),
  unit_price numeric(14, 2) NOT NULL CHECK (unit_price >= 0),
  discount_kind text CHECK (discount_kind IN ('percent', 'amount')),
  discount_value numeric(14, 2),
  line_total numeric(14, 2) NOT NULL CHECK (line_total >= 0),
  CHECK ((discount_kind IS NULL) = (discount_value IS NULL)),
  CHECK (discount_value > 0 AND (discount_kind <> 'percent' OR discount_value <= 100)),
  UNIQUE (tenant_id, budget_id, position),
  FOREIGN KEY (tenant_id, budget_id) REFERENCES budgets (tenant_id, id) ON DELETE CASCADE,
  CONSTRAINT budget_items_catalog_fk
    FOREIGN KEY (tenant_id, catalog_item_id) REFERENCES catalog_items (tenant_id, id)
);
CREATE INDEX budget_items_catalog_idx ON budget_items (tenant_id, catalog_item_id)
  WHERE catalog_item_id IS NOT NULL;

CREATE INDEX audit_logs_entity_idx
  ON audit_logs (tenant_id, entity_type, entity_id, created_at DESC);

CREATE TRIGGER budgets_updated_at BEFORE UPDATE ON budgets
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE budget_counters ENABLE ROW LEVEL SECURITY;
ALTER TABLE budget_counters FORCE ROW LEVEL SECURITY;
ALTER TABLE budgets ENABLE ROW LEVEL SECURITY;
ALTER TABLE budgets FORCE ROW LEVEL SECURITY;
ALTER TABLE budget_items ENABLE ROW LEVEL SECURITY;
ALTER TABLE budget_items FORCE ROW LEVEL SECURITY;

CREATE POLICY budget_counters_active ON budget_counters TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
CREATE POLICY budgets_active ON budgets TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
CREATE POLICY budget_items_active ON budget_items TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));

-- O contador não se apaga, o número não muda, e os itens são regravados inteiros.
GRANT SELECT, INSERT, UPDATE (last_number) ON budget_counters TO app_user;
GRANT SELECT, INSERT, DELETE,
  UPDATE (customer_id, title, notes, valid_until, discount_kind, discount_value, subtotal,
          discount_total, total, search_text, archived_at, revision)
  ON budgets TO app_user;
GRANT SELECT, INSERT, DELETE ON budget_items TO app_user;

INSERT INTO permissions (key, description) VALUES
  ('budgets.write', 'Criar e mudar orçamentos');
INSERT INTO role_permissions (role_key, permission_key) VALUES
  ('owner', 'budgets.write'), ('admin', 'budgets.write'), ('sales', 'budgets.write');
```

## O que o bloco 3 encontra pronto

| A proposta precisa de | Onde fica |
|---|---|
| Apontar para um orçamento da mesma empresa | `UNIQUE (tenant_id, id)` em `budgets` |
| Conferir a `revision` do orçamento ao enviar | `repo::lock`, que a edição também usa |
| Número e validade sugerida | `number` e `valid_until` |
| Congelar itens, descontos e totais como texto | Os tipos de `BudgetDetails`, já em JSON |
| Duplicar a partir do conteúdo aprovado | `service::copy_of` recebe conteúdo |
| Situação na lista, no filtro e na página do cliente | `BudgetSummary` ganha `state`, e a lista, `?state=` |
| Travar a edição, o cliente e a exclusão | Regras novas dentro de `update`, `set_archived` e `delete`, depois da trava |

## Critérios de pronto e onde cada um é provado

| Critério da especificação | Prova |
|---|---|
| Exemplos da seção 7 e casos de borda | Tabelas da Tarefa 2 e `contas_batem_com_inteiros` |
| Prévia e valor gravado sempre iguais | `previa_e_gravado_sao_iguais`, `o_que_a_previa_recusa_o_salvamento_tambem` |
| Mudar o catálogo não altera um orçamento | `mudar_o_catalogo_nao_muda_o_orcamento`; cenário "Catálogo muda depois" |
| Dois ao mesmo tempo, números diferentes | `dois_ao_mesmo_tempo`, `os_dois_primeiros_da_empresa` |
| Não aceita cliente nem item de outra empresa | `cliente_de_outra_empresa`, `item_de_outra_empresa`, `orcamento_so_aponta_para_a_propria_empresa` |
| Só com o teclado e a 375 px | Cenários "Só teclado", "Celular" e "Acessibilidade" |
| Recarregar ou entrar de novo devolve o que se digitava | Cenários "Recarregar no meio" e "Sessão vencida" |
| Duplicar copia itens e descontos para um número novo | `duplicar`; cenário "Vida de um orçamento" |

## Fora deste bloco

Situação e filtro por situação, trava depois da aprovação, "cliente só muda antes do primeiro envio", exclusão impedida por proposta e duplicação do conteúdo aprovado (bloco 3). PDF do orçamento, indicadores do Início e orçamentos no `seed-demo` (bloco 4). Desconto por quantidade, impostos, outras moedas e importação não fazem parte da Etapa 5.

## Decisões a confirmar

Da mais cara para a mais barata de mudar depois. Todas já têm uma escolha feita no plano.

1. **A numeração de toda empresa começa em 1.** Quem já usa outro sistema e está no orçamento 350 não consegue continuar de lá. Dá para acrescentar a escolha do primeiro número depois, mas os orçamentos já criados ficam com o número que têm. Um orçamento excluído deixa um buraco na sequência.
2. **Os centavos são arredondados item por item**, e o total soma os valores já arredondados. É o que a pessoa confere na calculadora linha por linha. Mudar depois deixaria orçamentos antigos com uma conta e novos com outra.
3. **Duplicar mantém os preços do orçamento original**, mesmo que o catálogo tenha mudado, e deixa a validade em branco. A alternativa é atualizar pelos preços de hoje.
4. **Criar um cliente dentro do orçamento pede nome e tipo**, Pessoa ou Empresa, porque o cadastro exige os dois. A especificação dizia só o nome.
5. **Cliente arquivado não recebe orçamento novo**, nem cópia de um antigo. É preciso desarquivar antes.
6. **Todos da empresa veem o histórico do orçamento**, com o nome de quem mudou e o total antes e depois, até quem só tem a função Leitura e mesmo depois de a pessoa sair da empresa.
7. **O que não foi salvo fica guardado só naquela aba**, mesmo que a pessoa escolha sair da página, e só volta para a mesma conta. Fechar a aba apaga.
8. **A situação do orçamento (enviada, aprovada…) só aparece no bloco 3**, junto com as propostas. Até lá, a lista mostra número, título, cliente, data e total.
