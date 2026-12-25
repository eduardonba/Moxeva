# Etapa 5, bloco 1 — Clientes e catálogo: plano de implementação

**Objetivo:** cadastrar, buscar, editar, arquivar e excluir clientes, contatos, produtos e serviços, com cada função fazendo só o que pode e nenhuma empresa vendo os dados de outra.

**Arquitetura:** dois módulos novos na API, `customers` e `catalog`, no molde de `members`. A busca usa uma coluna já normalizada, que serve também para a ordem alfabética. Toda edição prende a linha, compara a `revision` que a pessoa leu e audita na mesma transação. As telas são formulários comuns, que funcionam sem JavaScript.

**Stack:** a da Etapa 4. `rust_decimal` passa a dependência direta, na versão que o SQLx já usa. Nada é baixado.

**Especificação:** [etapa-5-modulos-comerciais.md](../specs/etapa-5-modulos-comerciais.md), seções 4.1, 4.2, 5, 6.1, 9, 10, 11, 12 e 13 (**bloco 1**).

## Restrições globais

- Valem as restrições dos planos do [bloco 1](etapa-4-bloco-1-plano.md#restrições-globais) e do [bloco 2](etapa-4-bloco-2-plano.md#restrições-globais) da Etapa 4: SQL só por macros em `src/`, sem `unwrap` fora de testes, textos em português, só tokens de estilo do projeto, nunca `tenant_id` nem `user_id` em corpo, resposta ou endereço.
- Tamanhos, em caracteres: nome 120, observações 2.000, descrição 500, unidade 12, código 40, telefone 30, cargo 80, campos de endereço 120, busca 120.
- Limites por empresa: **10.000** clientes e **5.000** itens, contando os arquivados. Por cliente: **10** contatos.
- Preço: texto decimal com até 2 casas, de `0` a `999999999999.99`. Casas a mais são recusadas, não arredondadas.
- Nenhum dado pessoal em log ou auditoria: a auditoria guarda o **nome dos campos** que mudaram.
- Páginas de 25. No banco, listas e busca em até 50 ms com 10 mil clientes.
- WCAG 2.2 AA nos dois temas, a partir de 375 px. Tudo neste bloco funciona sem JavaScript.
- A API e o site abertos nos terminais precisam ser parados antes da Tarefa 1 e voltam ao ar no fim.
- **Uma suíte pesada por vez.** Commits: um por tarefa, na `main`, sem push.

## Ordem de execução

Cada compilação da API leva de 10 a 24 minutos nesta máquina, então as tarefas são agrupadas:

1. Os testes das Tarefas 1 a 5 são escritos e rodados juntos, para vê-los falhar com uma compilação só. O mesmo vale para vê-los passar.
2. Enquanto a API compila, escrevo os testes e as telas das Tarefas 6 a 8.
3. Com a API pronta, ela é revisada enquanto os testes do site rodam, e o plano do bloco 2 é rascunhado.

## Diferenças em relação à especificação

- **Só entram as permissões `customers.write` e `catalog.write`.** As de orçamentos e propostas chegam com os blocos que as usam.
- **O índice novo da auditoria fica para o bloco 2**, que é quem lê o histórico.
- **Excluir ainda não tem o caso "já apareceu num orçamento".** A recusa e o teste entram no bloco 2, com a tabela de orçamentos.
- **Pessoa usa CPF e empresa usa CNPJ.** O banco também confere, e o aviso diz qual tipo escolher.
- **Telefone fica como foi digitado**, com pelo menos 8 números, para aceitar ramal. Só os números entram na busca.
- **Arquivar não muda a `revision`:** quem está editando naquele momento salva normalmente, e o cadastro continua arquivado.
- **Quem recebe o aviso de edição simultânea decide:** a tela mostra o que mudou, mantém o que foi digitado, e salvar de novo substitui.
- **Os limites de 10.000 e 5.000 podem passar por poucas unidades** se várias pessoas cadastrarem no mesmo instante. O de 10 contatos é exato.
- **Três correções entram junto,** porque as telas novas dependem delas: o campo de preço não enviava nada sem JavaScript; a API perdia os erros de campos aninhados, como o endereço; e, com o log em `debug`, o texto buscado aparecia nele.
- **Duas pendências do bloco 3 da Etapa 4 entram também** (1 e 11): "Cancelar" ativo durante o envio e botão de paginação desabilitado sem aviso ao leitor de tela.

## Foco da revisão

1. **Buscar `12.345.678/0001-95`, `(11) 98765` ou `50%`:** pontuação de documento e telefone não importa, e `%` e `_` são texto comum. Tarefas 1 e 2.
2. **Colar um texto com quebras de linha do Windows, perto do limite:** conta como a tela conta, sem recusar por caracteres que a pessoa não vê. Tarefas 1 e 6.
3. **Documento repetido de um cliente arquivado:** o aviso leva a ele, e o que foi digitado continua na tela. Tarefas 2 e 7.
4. **Excluir o último item da última página, ou excluir enquanto outra pessoa edita:** aparece a página anterior; quem edita lê que o cadastro não existe mais, sem erro interno. Tarefas 3 e 7.
5. **Nome com 120 letras sem espaço, ou com caracteres que crescem ao normalizar:** não quebra a tela de 375 px nem estoura o índice do banco. Tarefas 1, 7 e 9.

## Contrato de erros

Acrescenta aos da Etapa 4:

| Status | `type` | Quando |
|---|---|---|
| 409 | `duplicate` | Documento ou código já usado na empresa. Traz `errors` com o campo e `existing: { id, archived }` |
| 409 | `stale` | A `revision` enviada não é a atual |
| 409 | `customer-limit` · `catalog-limit` · `contact-limit` | 10.000 clientes, 5.000 itens ou 10 contatos |
| 422 | `validation` | `document`: `invalid_document`, `wrong_kind`; `unit_price`: `invalid_amount`; `q`: `too_long` |

---

### Task 1: Tabelas, permissões e regras de texto

**Files:**
- Create: `database/migrations/20261224000002_customers_catalog.up.sql` e `.down.sql`, `apps/api/src/shared/{search.rs,tax_id.rs,money.rs,address.rs}`
- Modify: `apps/api/Cargo.toml`, `shared/{mod.rs,validation.rs,middleware.rs}`, `modules/tenants/{role.rs,access.rs}`, `tests/api/{tenant_isolation.rs,common/mod.rs}`, `tests/logs.rs`

**Interfaces:**
- Produces:
  - `search::normalize(&str) -> String`: NFD sem acentos, minúsculas, controle vira espaço, espaços repetidos viram um
  - `search::text(name: &str, extra: &[Option<&str>]) -> String`: partes normalizadas unidas por `\n`, com o nome primeiro, cortadas em 2.000 bytes sem partir uma letra: o índice do banco aceita cerca de 2.700
  - `search::Needle { text: String, compact: Option<String> }` e `Needle::parse(&str) -> Option<Needle>`: vazio dá `None`; `compact` são só letras e números, e só existe se a busca tem algum número
  - `tax_id::normalize(&str) -> String` (só letras e números, maiúsculas) e `tax_id::Kind { Cpf, Cnpj }` com `Kind::of(&str) -> Option<Kind>`, que só reconhece documentos com dígitos corretos
  - `Money`: `Money::parse(&str) -> Result<Money, ValidationError>`, `Serialize` como `"1234.50"`, `ToSchema` como texto
  - `Address { postal_code, street, number, complement, district, city, state }`, todos `Option<String>`; `Address::is_empty`
  - `validation::{optional, multiline}` para `deserialize_with`: vazio vira `None`; `multiline` troca `\r\n` por `\n`. O campo continua obrigatório no JSON, podendo ser `null`, para um `PUT` incompleto não apagar dados
  - `validation::{label(max), long_text(max), phone}`; `from_validation` passa a incluir os erros de structs aninhadas, com o nome do campo de dentro (`postal_code`)
  - `Permission::{CustomersWrite, CatalogWrite}` e marcadores de mesmo nome em `access.rs`

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `CASES` de isolamento | Ganha `customers`, `customer_contacts` e `catalog_items`: os testes gerais passam a cobri-las |
| `MATRIX` | `customers.write` para Dono, Administrador e Vendas; `catalog.write` para Dono e Administrador |
| `contato_so_aponta_para_cliente_da_empresa` | Contato na própria empresa com cliente de outra falha com `23503` |
| `cadastro_nao_muda_de_empresa` | `UPDATE` de `tenant_id` e de `id` nas três tabelas falha com `42501` |
| `documento_combina_com_o_tipo` | CPF em empresa e CNPJ em pessoa falham com `23514`; nulo passa nos dois |
| `busca_ignora_acento_e_pontuacao` | `"  ÁGUA & Luz "` → `agua & luz`; `12.345.678/0001-95` tem `compact` `12345678000195`; `"."` e `"ana"` não têm; `"\0"` dá `None` |
| `texto_de_busca_cabe_no_indice` | Nome com 120 `각` e e-mail com 250 (cada um vira 9 bytes): no máximo 2.000 bytes, e o banco aceita a linha |
| `cpf_e_cnpj` | `529.982.247-25` e `12.ABC.345/01DE-35` valem; com um dígito trocado, `111.111.111-11`, CNPJ de zeros, 13 posições e letra nos 2 últimos, não |
| `dinheiro_exato` | `0`, `10.5` → `10.50`, `999999999999.99` valem; `-1`, `1.234`, `1e3`, `1,5`, `+1`, `" "` e 13 dígitos dão `invalid_amount` |
| `texto_longo_normaliza_quebras` | 1.000 linhas `a\r\n` (3.000 caracteres) viram 2.000 e passam; `\0` é recusado |
| `erro_de_campo_aninhado_aparece` | CEP de 7 números devolve `postal_code` em `errors` |
| `busca_nao_vai_para_o_log` (em `logs.rs`) | `GET …/customers?q=52998224725` com nível `debug`: o número não aparece, e o caminho sim |

- [ ] **Step 2: Rodar e ver falhar.** `.\scripts\api.ps1 test`, com os testes das Tarefas 1 a 5 já escritos. Os tipos novos entram antes como esqueletos que devolvem erro, para o teste compilar e falhar pelo motivo certo.
- [ ] **Step 3: Escrever a migration.** As regras de `customers` e `customer_contacts` foram ensaiadas em `app_test`, numa transação desfeita.

```sql
CREATE TABLE customers (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  kind text NOT NULL CHECK (kind IN ('person', 'company')),
  name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
  document text CHECK ((kind = 'person' AND document ~ '^[0-9]{11}$')
                    OR (kind = 'company' AND document ~ '^[0-9A-Z]{12}[0-9]{2}$')),
  email citext CHECK (char_length(email::text) BETWEEN 3 AND 254),
  phone text CHECK (char_length(phone) BETWEEN 8 AND 30),
  address jsonb,
  notes text CHECK (char_length(notes) BETWEEN 1 AND 2000),
  search_text text COLLATE "C" NOT NULL,
  archived_at timestamptz,
  revision integer NOT NULL DEFAULT 1,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, id)
);
CREATE UNIQUE INDEX customers_document_idx ON customers (tenant_id, document)
  WHERE document IS NOT NULL;
CREATE INDEX customers_search_idx ON customers (tenant_id, search_text, id);
```

  `customer_contacts`: `id`, `tenant_id`, `customer_id`, `name` (1 a 120), `role` (1 a 80), `email`, `phone`, `created_at`, `updated_at`; `FOREIGN KEY (tenant_id, customer_id) REFERENCES customers (tenant_id, id) ON DELETE CASCADE` e índice nas mesmas colunas. `catalog_items`: `id`, `tenant_id`, `kind` (`product`, `service`), `code` (1 a 40), `name` (1 a 120), `description` (1 a 500), `unit` (1 a 12, obrigatória), `unit_price numeric(14,2) CHECK (unit_price >= 0)`, `search_text`, `archived_at`, `revision` e datas, com `UNIQUE (tenant_id, id)`, único parcial `catalog_items_code_idx (tenant_id, lower(code))` e índice de busca igual ao de clientes.

  As três: RLS `ENABLE` e `FORCE`, uma policy com `USING` e `WITH CHECK` por `app_current_tenant()`, gatilho `set_updated_at` e `GRANT SELECT, INSERT, DELETE` mais `UPDATE` só nas colunas editáveis (nunca `id`, `tenant_id`, `customer_id` nem `created_at`). As duas permissões entram em `permissions` e `role_permissions`.

- [ ] **Step 4: Aplicar no banco de desenvolvimento** com `api.ps1 migrate`, antes de escrever as consultas: as macros do SQLx conferem cada uma contra ele ao compilar.
- [ ] **Step 5: Implementar** os utilitários. O span do `TraceLayer` passa a ter método e caminho, sem a parte depois de `?`.
- [ ] **Step 6: Rodar e ver passar** junto com as Tarefas 2 a 5. Provar em `app_test`, numa transação desfeita, que `down` e `up` rodam em sequência.
- [ ] **Step 7: Commit** `feat(db): clientes, contatos e catálogo`

---

### Task 2: Listar, ver e criar clientes

**Files:**
- Create: `apps/api/src/modules/customers/{mod.rs,routes.rs,service.rs,repo.rs,dto.rs}`
- Modify: `modules/mod.rs`, `openapi.rs`, `shared/error.rs`
- Test: `apps/api/tests/api/customers.rs`

**Interfaces:**
- Consumes: Tarefa 1; `Authorized`, `TenantTx`, `PageQuery`, `Page<T>`, `audit::record`
- Produces:
  - `CustomerInput { kind, name, document, email, phone, address, notes }`: corpo do `POST`
  - `CustomerSummary { id, kind, name, document, email, phone, archived }`
  - `CustomerDetails`: os campos de `CustomerInput` mais `id`, `revision`, `archived`, `created_at`, `updated_at` e `contacts: Vec<Contact>`
  - `ListQuery<K> { q, kind: Option<K>, archived: bool }` em `shared/pagination.rs`, extrator usado também pelo catálogo; `archived` ausente é `false` e mostra só os ativos
  - `AppError::{Duplicate { field, existing: Option<Existing> }, Stale, CustomerLimit, ContactLimit, CatalogLimit}`; `Problem` ganha `existing` opcional
  - `GET /v1/t/{slug}/customers`, `GET …/{id}` (`Member`) e `POST` (`CustomersWrite`, 201)

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `cria_e_le_de_volta` | Todos os campos; documento e e-mail normalizados; `revision` 1; auditoria `customer.created` só com nomes de campos |
| `so_o_nome_e_obrigatorio` | Só nome e tipo, o resto `null`, dá 201. Um campo ausente dá 422 |
| `documento_invalido_ou_do_outro_tipo` | `invalid_document` e `wrong_kind` no campo `document` |
| `documento_repetido_aponta_para_o_cadastro` | 409 `duplicate` com o `id` do existente; arquivado, `archived: true`. O mesmo documento em outra empresa passa |
| `dois_cadastros_ao_mesmo_tempo_com_o_mesmo_documento` | Um 201 e um 409, nunca 500 |
| `busca_por_nome_documento_email_e_telefone` | `joao`, `JOÃO`, `529.982`, `98765-43` e parte do e-mail encontram; `%` e `_` só encontram quem os tem |
| `filtros_e_paginas` | Tipo, arquivados, ordem alfabética sem acento, 26 clientes em 2 páginas, página 99 → 2; `kind=x` e `q` de 121 dão 422 |
| `cliente_de_outra_empresa_nao_existe` | Todas as rotas com `{id}` alheio dão 404, e o mesmo pedido na própria empresa funciona |
| `limite_de_clientes` | Com 10.000 inseridos direto no banco, o seguinte dá 409 `customer-limit`. O teste apaga as linhas no fim, para `app_test` não crescer a cada execução |

- [ ] **Step 2: Implementar.** O duplicado é descoberto pelo erro `23505` do índice `customers_document_idx`; a transação é desfeita, e outra busca o existente. Filtro: `strpos(search_text, $text) > 0 OR strpos(search_text, $compact) > 0`. Ordem: `search_text, id`.
- [ ] **Step 3: Rodar e ver passar** `customers::` e `access::`.
- [ ] **Step 4: Commit** `feat(api): cadastro e busca de clientes`

---

### Task 3: Editar, arquivar e excluir clientes

**Files:**
- Modify: `modules/customers/{routes.rs,service.rs,repo.rs,dto.rs}`
- Test: `apps/api/tests/api/customer_changes.rs`

**Interfaces:**
- Produces:
  - `CustomerUpdate`: os campos de `CustomerInput` mais `revision: i32`; `PUT …/{id}` → 200 `CustomerDetails`
  - `POST …/{id}/archive`, `POST …/{id}/restore` e `DELETE …/{id}` → 204
  - `repo::lock(&mut TenantTx, Uuid) -> Result<Option<CustomerRow>, AppError>` com `FOR UPDATE`, usado também pelos contatos

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `edita_e_sobe_a_revisao` | 200, `revision` 2, busca encontra o nome novo e não o antigo; auditoria `customer.updated` com `{"fields": ["email", "phone"]}`, sem valores |
| `salvar_sem_mudar_nada` | 200, `revision` igual, nenhuma auditoria |
| `revisao_antiga_e_recusada` | 409 `stale`, e nada muda |
| `duas_edicoes_ao_mesmo_tempo` | Com a linha presa de propósito, uma dá 200 e a outra 409 |
| `trocar_para_documento_de_outro_cliente` | 409 `duplicate` com o `id` do outro |
| `arquivar_e_desarquivar` | Some da lista, aparece com `archived=true`, volta; `revision` igual; repetir dá 204 sem nova auditoria |
| `excluir_leva_os_contatos` | 204, depois 404; editar um excluído dá 404 |

- [ ] **Step 2: Implementar:** prender, comparar a `revision`, calcular os campos que mudaram, gravar e auditar.
- [ ] **Step 3: Rodar e ver passar** `customer_changes::`.
- [ ] **Step 4: Commit** `feat(api): edição, arquivo e exclusão de clientes`

---

### Task 4: Contatos

**Files:**
- Create: `modules/customers/contacts.rs`
- Modify: `modules/customers/{mod.rs,routes.rs,repo.rs,dto.rs}`
- Test: `apps/api/tests/api/customer_contacts.rs`

**Interfaces:**
- Produces: `ContactInput { name, role, email, phone }`, só o nome obrigatório; `Contact` com `id`; `POST …/{id}/contacts` (201), `PUT` e `DELETE …/contacts/{contact_id}` (200 e 204), todas com `CustomersWrite`

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `cria_edita_e_remove_contato` | Aparecem no cliente em ordem de cadastro; auditoria `customer.contact_added`, `contact_updated` e `contact_removed`, sem valores |
| `contato_de_outro_cliente` | `contact_id` que existe, mas em outro cliente da mesma empresa, dá 404 |
| `no_maximo_dez_contatos` | Dois pedidos ao mesmo tempo com 9 cadastrados: um 201 e um 409 `contact-limit` |

- [ ] **Step 2: Implementar,** com `repo::lock` antes de contar.
- [ ] **Step 3: Rodar e ver passar** `customer_contacts::`.
- [ ] **Step 4: Commit** `feat(api): contatos de clientes`

---

### Task 5: Catálogo

**Files:**
- Create: `apps/api/src/modules/catalog/{mod.rs,routes.rs,service.rs,repo.rs,dto.rs}`
- Modify: `modules/mod.rs`, `openapi.rs`, `docs/api/openapi.json`, `apps/web/src/lib/api/schema.d.ts`
- Test: `apps/api/tests/api/catalog.rs`

**Interfaces:**
- Produces: `CatalogItemInput { kind, code, name, description, unit, unit_price }`, `CatalogItemUpdate` com `revision`, `CatalogItem` com `id`, `revision`, `archived` e datas; as rotas de clientes sob `/catalog`, sem contatos, com `CatalogWrite` nas de escrita

- [ ] **Step 1: Testes que falham:** os das Tarefas 2 e 3 que se aplicam (criar, busca por nome e código, filtros, revisão, duplicado, arquivar, excluir, outra empresa, limite de 5.000) e mais:

| Teste | Verificação |
|---|---|
| `preco_volta_como_foi_gravado` | `0`, `0.10` e `999999999999.99` voltam com 2 casas, como texto; número no JSON dá 422 |
| `codigo_repetido_sem_diferenciar_maiusculas` | `AB-1` e `ab-1` dão 409 `duplicate` no campo `code`; dois itens sem código passam |
| `mudanca_de_preco_fica_na_auditoria` | `catalog.updated` com `{"fields": ["unit_price"], "unit_price": {"from": "10.00", "to": "12.00"}}` |
| `vendas_le_mas_nao_muda` | `GET` 200 e as cinco de escrita 403 |

- [ ] **Step 2: Implementar.** O que ficar igual ao de clientes (lista com busca, duplicado, comparação de campos) vai para `shared/`, sem abstração por tabela.
- [ ] **Step 3: Rodar e ver passar** a suíte completa da API e `api.ps1 check`.
- [ ] **Step 4: Gerar o contrato:** `api.ps1 prepare`, `api.ps1 openapi` e `npx --yes pnpm@12.30.1 --filter web run api:types`.
- [ ] **Step 5: Commit** `feat(api): catálogo de produtos e serviços`

---

### Task 6: Peças das telas

**Files:**
- Create: `apps/web/src/lib/schemas/{customer.ts,catalog.ts}`, `lib/utils/document.ts`, `lib/config/states.ts`, `lib/features/records/{ListFilters.svelte,ConflictAlert.svelte,DuplicateAlert.svelte,list-query.ts}`
- Modify: `lib/schemas/text.ts`, `lib/server/api/{form.ts,problem.ts}`, `lib/utils/api-form.ts`, `lib/components/ui/{money-input/MoneyInput.svelte,confirm-form/ConfirmForm.svelte,action-form/ActionForm.svelte,dialog/dialog-content.svelte,pagination/Pagination.svelte}`, `lib/features/tenants/{nav.ts,roles.ts}`
- Test: um `*.spec.ts` por peça

**Interfaces:**
- Produces:
  - `optionalText(max)`, `longText(max)` (conta `\r\n` como 1), `phoneField`, `documentField`, `moneyField(whenEmpty)`: aceita `1.234,56` e o decimal canônico, e devolve o canônico
  - `customerSchema` e `contactSchema` com campos planos (`postal_code`, `street`…); `toCustomerBody(data)` monta o `address` e troca vazio por `null`
  - `formatDocument(document: string): string`
  - `readListQuery(url: URL, kinds: readonly K[]) -> { q, kind, archived, page }`: valor inválido vira o padrão; `listHref(address, query, page)`
  - `ListFilters { query, kinds, label }`: formulário `GET` com busca, tipo e situação
  - `FormMessage` ganha `{ kind: 'duplicate', existing: { id: string; archived: boolean } | null }` e `{ kind: 'stale', changes: { label: string; value: string }[] }`

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `MoneyInput` | Renderizado no servidor, o campo visível tem o `name`; com JavaScript, vai o valor canônico, uma vez só |
| `moneyField` | `1.234,5` → `1234.50`; `1234.50` fica igual; `12,345` e texto são recusados |
| `documentField` | Os mesmos exemplos do teste da API |
| `formatDocument` | `529.982.247-25` e `12.ABC.345/01DE-35` |
| `ListFilters` | Envia por `GET` sem JavaScript; mudar um filtro aplica na hora; "Limpar" só aparece com algo aplicado; a busca volta para a página 1 |
| `ConflictAlert` | Lista cada campo e o valor atual; diz que salvar de novo substitui |
| `DuplicateAlert` | Link para o cadastro existente; arquivado, diz isso |
| `applyProblem` | `duplicate` marca o campo e leva `existing`; `stale` não apaga o que foi digitado |
| `ConfirmForm` | Durante o envio, Cancelar fica desabilitado e Esc não fecha |
| `Pagination` | O passo sem destino é anunciado como desabilitado |
| `tenantNav` | Clientes e Catálogo depois de Início, para todas as funções |

- [ ] **Step 2: Rodar e ver falhar.** `vitest --run <arquivos>`
- [ ] **Step 3: Implementar.** O texto de Vendas em `ROLE_HINT` passa a "Cuida dos clientes e usa o catálogo, sem mudar os preços dele. Não vê a lista de membros."
- [ ] **Step 4: Rodar e ver passar,** com `check` e `lint`.
- [ ] **Step 5: Commit** `feat(web): peças para cadastros`

---

### Task 7: Telas de clientes

**Files:**
- Create: `routes/(app)/t/[slug=slug]/clientes/{+page.server.ts,+page.svelte}`, `clientes/novo/…`, `clientes/[id]/…`, `clientes/[id]/editar/…`, `lib/features/customers/{CustomerForm.svelte,CustomerTable.svelte,ContactList.svelte,ContactForm.svelte}`
- Modify: `routes/(app)/t/[slug=slug]/+page.svelte`, `scripts/report-bundle.ts`
- Test: um `*.spec.ts` por página e componente

**Interfaces:**
- Consumes: Tarefas 5 e 6
- Produces: em `/clientes/[id]`, as actions `arquivar`, `desarquivar`, `excluir`, `contato`, `editar-contato` e `remover-contato`

- [ ] **Step 1: Testes que falham**

| Peça | Verificação |
|---|---|
| `/clientes` | Nome, documento e contato; no celular, só o nome com o resto embaixo. Vazia: "Cadastrar cliente". Busca sem resultado: diz o que foi buscado e oferece limpar. "Novo cliente" só com `customers.write` |
| `/clientes/novo` | Sem permissão, 403. O rótulo do documento acompanha o tipo; sem JavaScript, "CPF ou CNPJ". Observações: "Só a sua equipe vê". Depois de salvar, abre o cliente |
| `/clientes/[id]` | Só os campos preenchidos; e-mail e telefone são links; contatos; "Arquivado" marcado. Leitura não vê nenhuma ação |
| `/clientes/[id]/editar` | Ao dar 409 `stale`, busca o cadastro atual, mostra o que mudou, mantém o que foi digitado e passa a `revision` nova ao formulário |
| Excluir | O diálogo diz que os contatos vão junto e sugere arquivar. Depois, vai para `/clientes?excluido=1`, que mostra "Cliente excluído" também sem JavaScript |
| Contatos | Adicionar e editar em `<details>`. O erro de um contato não aparece no outro. Com 10, "Adicionar" dá lugar a uma explicação |
| Identificador malformado no endereço | Página não encontrada, sem chamar a API |
| Início | "Cadastrar cliente" para quem pode, ao lado de "Convidar pessoas" |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.**
- [ ] **Step 4: Rodar e ver passar,** com `check` e `lint`.
- [ ] **Step 5: Commit** `feat(web): clientes e contatos`

---

### Task 8: Telas do catálogo

**Files:**
- Create: `routes/(app)/t/[slug=slug]/catalogo/{+page.server.ts,+page.svelte}`, `catalogo/novo/…`, `catalogo/[id]/…`, `lib/features/catalog/{CatalogForm.svelte,CatalogTable.svelte}`
- Modify: `scripts/report-bundle.ts`
- Test: um `*.spec.ts` por página e componente

- [ ] **Step 1: Testes que falham**

| Peça | Verificação |
|---|---|
| `/catalogo` | Nome, tipo, código, unidade e preço em reais, alinhado à direita. "Novo item" só com `catalog.write` |
| `/catalogo/novo` | Unidade começa em "un", com sugestões (`un`, `hora`, `dia`, `mês`, `m²`, `kg`). Preço inválido não apaga o resto |
| `/catalogo/[id]` | Quem pode, edita, arquiva e exclui; quem não pode, só lê. Diz que mudar o preço não altera orçamentos já feitos. Mesmo tratamento de `stale` e `duplicate` dos clientes |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.**
- [ ] **Step 4: Rodar e ver passar** a suíte completa do Vitest, `check` e `lint`.
- [ ] **Step 5: Commit** `feat(web): catálogo de produtos e serviços`

---

### Task 9: Ponta a ponta

**Files:**
- Create: `apps/web/tests/accounts/{customers.e2e.ts,catalog.e2e.ts}`
- Modify: `tests/accounts/{helpers.ts,a11y.e2e.ts}`

- [ ] **Step 1: Cenários**

| Cenário | Verificação |
|---|---|
| Vida de um cliente | Cadastrar, buscar sem acento e pelo CPF com pontos, editar, adicionar contato, arquivar, desarquivar e excluir |
| Duas abas editando | A segunda lê o que mudou, não perde o que digitou e consegue salvar |
| Documento repetido | O aviso leva ao cadastro arquivado, que é desarquivado ali |
| Sem JavaScript | Todo o caminho do cliente e do item, com preço `1.234,56`, busca e filtros |
| Funções | Vendas cadastra cliente e só lê o catálogo; Leitura só lê; o endereço de edição aberto direto dá 403 |
| Outra empresa | O endereço de um cliente com o `slug` de outra empresa da mesma pessoa dá "Página não encontrada" |
| Celular | 375 px com nome de 120 letras sem espaço: sem rolagem horizontal na página |
| Teclado | Buscar, abrir, editar, excluir e confirmar, com o foco voltando a um lugar que existe |
| Acessibilidade | axe em todas as telas novas (cheias, vazias, com erro, com aviso de conflito): 2 temas, 1280 e 375 px |

- [ ] **Step 2: Rodar** as duas suítes do Playwright, uma depois da outra, até passar.
- [ ] **Step 3: Quebrar de propósito, uma por vez, e ver um teste falhar:** a policy de cada uma das 3 tabelas; o `WITH CHECK` de clientes; a chave composta dos contatos; o filtro por cliente nos contatos; a comparação da `revision`; a trava da edição e a dos contatos; a permissão de escrita de cada módulo; os dígitos do CPF e do CNPJ; os valores fora da auditoria; e a busca fora do log.
- [ ] **Step 4: Commit** `test(web): clientes e catálogo de ponta a ponta`

---

### Task 10: Medição, documentação e revisão

**Files:**
- Modify: `docs/security/{security-architecture,threat-model,security-checklist,security-test-results}.md`, `docs/specs/etapa-5-modulos-comerciais.md` (marcar os 6 critérios, com o teste de cada um), `docs/architecture/modelo-de-dados.md`, `README.md`
- Create: `docs/planning/etapa-5-bloco-1-decisoes-e-pendencias.md`

- [ ] **Step 1: Medir** com 10 mil clientes, numa transação desfeita: contagem, primeira página, última página e busca pelas consultas da API, todas em até 50 ms. No ensaio do plano, deram 12, 0,1, 21 e 12 ms; a busca já inclui a contagem. Medir também o JavaScript inicial das telas novas.
- [ ] **Step 2: Revisão independente** do intervalo de commits, com o "Foco da revisão" deste plano. A da API começa assim que a Tarefa 5 termina; a do site, depois da Tarefa 8. Corrigir o que for importante, cada item com teste que falha antes; o resto vai para as pendências.
- [ ] **Step 3: Suítes completas** da API e do site, uma por vez, e `api.ps1 check`.
- [ ] **Step 4: Commit** `docs: resultados do bloco 1 da Etapa 5`
- [ ] **Step 5:** subir a API e o site de novo para a pessoa testar.

## Fora deste bloco

Orçamentos na página do cliente e a recusa de excluir quem já tem orçamento (bloco 2). Importar ou exportar listas, preencher endereço pelo CEP, fotos de produtos, estoque e campos personalizados não fazem parte da Etapa 5.
