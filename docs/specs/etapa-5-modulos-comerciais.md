# Etapa 5 — Clientes, catálogo, orçamentos, propostas, PDF e painel

- **Status:** aprovada (2026-12-24)
- **Base:** relatório da Etapa 1, seções 5, 6 e 9 ([etapa-1-relatorio-de-planejamento.md](../planning/etapa-1-relatorio-de-planejamento.md)); especificações da [Etapa 3](etapa-3-design-system.md) e da [Etapa 4](etapa-4-seguranca-e-autenticacao.md); ADR-0006 (catálogo e cópias), ADR-0007 (PDF) e ADR-0018 (contextos de RLS)
- **Muda decisões anteriores:** [ADR-0019](../decisions/0019-proposta-congelada-e-link-recopiavel.md)

## 1. Intenção

Fazer o caminho que paga as contas de quem usa o Moxeva: **cadastrar o cliente, montar o orçamento, enviar a proposta por link e receber o aceite**. Ao fim desta etapa, um freelancer consegue trabalhar com o sistema do começo ao fim.

A proposta que o cliente abre é a tela mais importante do produto. É a única que alguém de fora vê, quase sempre no celular, e é por ela que a empresa será julgada.

## 2. Objetivos, não objetivos e antiobjetivos

**Objetivos**
- Clientes com contatos, busca, filtros e a lista dos orçamentos de cada um.
- Produtos e serviços com preço, usados para preencher orçamentos.
- Orçamentos com itens, descontos e totais calculados só na API.
- Propostas nascidas **sempre de um orçamento** (decisão de 2026-12-24), abertas por link, com aprovação, recusa, vencimento e histórico.
- PDF de orçamentos e propostas, com a logo da empresa.
- Painel com números reais e definições claras.

**Não objetivos**
- Emissão fiscal, impostos, cobrança e controle de pagamentos.
- Assinatura digital certificada. O aceite é comercial, e a tela diz isso.
- Envio da proposta pelo sistema. A pessoa copia o link e manda por onde já conversa com o cliente.
- Texto formatado, anexos, vários modelos de proposta, desconto por quantidade e outras moedas.
- Prorrogar uma proposta vencida. Cria-se uma versão nova.
- Desfazer uma aprovação. Se o negócio cair depois, o orçamento é arquivado, mas continua contando como aprovado.
- Importar ou exportar planilhas.
- Limites por plano, tela de auditoria, retenção e anonimização de clientes (LGPD): Etapa 6.

**Antiobjetivos (fracasso mesmo que funcione)**
- Total calculado em dois lugares, ou com ponto flutuante.
- Uma proposta que muda depois de enviada.
- Link de um cliente que permita ler qualquer coisa além daquela proposta.
- Número no painel sem definição, ou inventado para preencher espaço.
- Perder o que a pessoa digitou no orçamento.

## 3. Abordagens consideradas

| Decisão | Opções | Escolha e motivo |
|---|---|---|
| Origem da proposta | Sempre de um orçamento · também do zero | **Sempre do orçamento** (decidido). Um só lugar para editar itens e preços. |
| Onde ficam os itens da proposta | Tabela `proposal_items` · documento congelado em `jsonb` | **Documento** (ADR-0019). A proposta enviada nunca muda e é sempre lida inteira. O link passa a precisar de uma única linha do banco, o que deixa a regra de isolamento simples de provar. |
| Mostrar o link de novo | Só uma vez · guardar o link no banco · recalcular com uma chave do servidor | **Recalcular** (ADR-0019). O banco continua guardando só a impressão digital, e a pessoa copia o link quando quiser. |
| Quem grava a resposta do cliente | Abrir o contexto da empresa a partir do link · contexto do link com permissão mínima | **Contexto do link**. O próprio banco garante que quem tem o link só responde àquela proposta. |
| Totais na tela | Repetir a conta no navegador · pedir uma prévia à API | **Prévia na API**, como decidido na Etapa 1. |
| PDF | Typst · printpdf · krilla · forme-pdf · navegador invisível | **Typst**, confirmado (seção 8). Mede-se antes de construir em cima. |
| Busca sem acento | Índice de trigramas · coluna já normalizada | **Coluna normalizada**. No ensaio, o PostgreSQL ignorou o índice de trigramas por causa do RLS; a coluna levou 7 ms com 10 mil clientes. |

## 4. Fluxos

### 4.1 Clientes

- Pessoa ou empresa. Só o **nome** é obrigatório. CPF ou CNPJ, e-mail, telefone, endereço e observações são opcionais.
- O documento é conferido pelos dígitos verificadores e é único dentro da empresa. Se o repetido for de um cliente arquivado, o aviso oferece desarquivá-lo. O CNPJ aceita letras nas 12 primeiras posições, como a [Receita Federal](https://www.gov.br/receitafederal/pt-br/centrais-de-conteudo/publicacoes/perguntas-e-respostas/cnpj/cnpj-alfanumerico.pdf) passou a emitir em julho de 2026.
- Cada cliente tem até 10 **contatos** (nome, cargo, e-mail, telefone).
- A busca encontra por nome, documento, e-mail e telefone, sem diferenciar acentos nem maiúsculas. Em documento e telefone, a pontuação não importa.
- **Excluir** só é possível se o cliente nunca apareceu num orçamento. Senão, **arquivar**: ele some das listas e da escolha, mas os documentos continuam certos. Dá para desarquivar.
- A página do cliente mostra os orçamentos dele e a situação de cada um. É o histórico de relacionamento.

### 4.2 Catálogo

- Uma lista só, com produtos e serviços, filtrável por tipo. Campos: tipo, nome, código opcional (único na empresa), descrição, unidade e preço.
- Excluir e arquivar seguem a regra dos clientes.
- Mudar o preço **não** altera orçamentos já feitos.

### 4.3 Orçamentos

1. "Novo orçamento" pede cliente e título. Quem ainda não tem o cliente cadastrado o cria ali mesmo, só com o nome.
2. O orçamento ganha um número, que cresce de 1 em 1 dentro da empresa e nunca é reaproveitado.
3. No editor, os itens vêm do catálogo ou são digitados na hora. Cada item guarda uma **cópia** de nome, descrição, unidade e preço, que pode ser ajustada só ali.
4. Os totais aparecem enquanto a pessoa digita, calculados pela API. Nada é gravado no banco até ela salvar, e sair com mudanças pendentes pede confirmação. O que foi digitado também fica guardado naquela aba do navegador, para não se perder se o celular a fechar ou se a sessão vencer. A cópia some ao salvar ou sair da conta.
5. O cliente do orçamento só pode ser trocado antes do primeiro envio. A validade do orçamento é sugerida na proposta; as observações saem só no PDF do orçamento.
6. Dá para editar um orçamento com proposta enviada, porque é assim que se prepara a versão seguinte. Com uma proposta **aprovada**, ele trava, e a página, o PDF e a duplicação passam a usar **o conteúdo aprovado**, mesmo que o orçamento tenha mudado depois do envio.
7. **Duplicar** cria outro orçamento, com número novo e os mesmos itens.
8. Excluir só é possível sem nenhuma proposta. Senão, arquivar, e só depois de cancelar a que estiver enviada: ninguém pode aprovar algo que a empresa não vê mais.

**Situação** mostrada na lista, sempre calculada, na primeira que valer: Aprovada; Enviada ou Visualizada; Rascunho; o resultado da última encerrada (Recusada, Vencida ou Cancelada); Sem proposta.

### 4.4 Propostas

```
Orçamento 12 ──criar──▶ Rascunho ──gerar link──▶ Enviada ──▶ Aprovada
                                                    │   └───▶ Recusada
                                                    ├───────▶ Vencida (passou da validade)
                                                    └───────▶ Cancelada (pela empresa, ou trocada por versão nova)
```

- A proposta usa o número do orçamento: **Proposta 12**. Uma nova tentativa é a **versão 2**, e assim por diante. Um número só evita que a empresa e o cliente falem de coisas diferentes.
- **Rascunho:** tem título, apresentação, condições e validade. Os itens ainda são os do orçamento, então corrigir o orçamento corrige o rascunho. As condições começam com o texto padrão da empresa, e a versão nova começa com os textos da anterior.
- **Gerar link** congela tudo: textos, itens, totais e os dados da empresa e do cliente que aparecem no documento. Daí em diante, nada muda, nem se o cadastro mudar. Exige pelo menos um item e uma validade entre hoje e 1 ano. Se alguém mudou o orçamento ou o rascunho depois que a pessoa abriu a página, o envio é recusado e ela confere de novo.
- Cada orçamento tem no máximo um rascunho e **uma proposta enviada ou aprovada**. Ao enviar a versão nova, a anterior é cancelada, ou marcada como vencida se já tiver passado da validade. Se o cliente aprovar a anterior nesse meio-tempo, o envio é recusado com o aviso de que ela acabou de ser aprovada. Depois de uma aprovação, não se cria nem se envia outra versão.
- **Trocar link** invalida o atual e cria outro para a mesma proposta. **Cancelar proposta** encerra e invalida o link. Uma vencida não aceita nenhum dos dois, porque já está encerrada.
- **Registrar resposta:** quando o cliente responde por telefone ou WhatsApp, a empresa marca a proposta como aprovada ou recusada. O histórico mostra quem registrou, e a tela nunca apresenta isso como um aceite do cliente.
- A proposta vale até o fim do dia da validade, no horário de São Paulo.

### 4.5 O que o cliente vê

`/p/<token>` abre a proposta como um documento, sem cadastro nem login.

| Situação | O que aparece |
|---|---|
| Enviada | O documento, **Aprovar** e **Recusar** |
| Aprovada ou recusada | O documento, com a resposta, a data e o nome de quem respondeu |
| Vencida | Só o nome da empresa, o número e a data em que venceu, com a orientação de pedir outra. A API também não envia o resto, nem o PDF |
| Link trocado, proposta cancelada ou link inventado | Uma única mensagem: o link não vale mais |

- **Aprovar** pede o nome. **Recusar** pede o nome e aceita um motivo. A resposta é definitiva, e uma confirmação avisa isso.
- Perto do botão: "Este é um aceite comercial. Registramos seu nome, a data e o conteúdo aprovado. Não é uma assinatura digital certificada."
- **Visualizada** conta só quando a página abre num navegador de verdade. WhatsApp e leitores de e-mail abrem links sozinhos para montar a prévia, e isso não pode virar uma visualização. O histórico registra a primeira; as seguintes só atualizam a data da última.
- Se quem abre está com sessão de um membro da empresa, a página avisa "Você está vendo como o cliente", não conta visualização e não deixa responder.
- A prévia do link no WhatsApp mostra só "Proposta de *nome da empresa*", sem valores nem o nome do cliente.
- Quem enviou recebe um **e-mail quando o cliente responde**, se ainda participar da empresa. Ele leva só o número da proposta, o resultado e um botão: nome e motivo são digitados por alguém sem conta, e não podem virar texto de um e-mail nosso.

### 4.6 Dados da empresa

Em Configurações: razão social, CPF ou CNPJ, e-mail, telefone, endereço, condições padrão das propostas e logo. Só o nome é obrigatório. O que for preenchido aparece nas propostas, inclusive o CPF de quem trabalha sem CNPJ, e a tela avisa isso ao lado do campo.

### 4.7 Painel

O Início da empresa passa a mostrar, para 30 dias, 90 dias ou 12 meses:

| Indicador | Definição |
|---|---|
| Clientes | Clientes não arquivados, hoje |
| Orçamentos criados | Quantidade e valor dos criados no período |
| Propostas em aberto | Enviadas e ainda dentro da validade, hoje: quantidade e valor |
| Aprovadas | Aprovadas no período: quantidade e valor |
| Taxa de conversão | Orçamentos aprovados ÷ encerrados no período. **Cada orçamento conta uma vez**, pelo resultado da última versão enviada: aprovada, recusada ou vencida. Cancelada não conta. Sem nenhum encerrado, mostra "—", nunca 0% |

- Um gráfico compara o valor enviado com o aprovado: por dia em 30 dias, por semana em 90 e por mês em 12 meses. Cada orçamento conta uma vez, pelo valor e pela data da última versão enviada; o aprovado, pela data da aprovação.
- Uma proposta vencida conta no dia em que venceu, não no dia em que alguém percebeu. Orçamentos arquivados continuam contando.
- As 10 atividades mais recentes: orçamentos criados e propostas enviadas, vistas, aprovadas e recusadas.
- Empresa nova vê os próximos passos (cadastrar cliente, montar orçamento), não um painel de zeros.

## 5. Permissões

Todo membro **lê** tudo da empresa: clientes, catálogo, orçamentos, propostas, PDFs e painel. Por isso não há permissões de leitura. As de escrita são quatro:

| Permissão | Dono | Administrador | Vendas | Leitura | Para quê |
|---|:-:|:-:|:-:|:-:|---|
| `customers.write` | ✓ | ✓ | ✓ | | Criar, editar, arquivar e excluir clientes |
| `catalog.write` | ✓ | ✓ | | | Mudar o catálogo e os preços |
| `budgets.write` | ✓ | ✓ | ✓ | | Criar, editar, duplicar, arquivar e excluir orçamentos |
| `proposals.write` | ✓ | ✓ | ✓ | | Criar, enviar, **ver o link**, trocar o link, registrar resposta e cancelar |

- `tenant.update`, que já existe, passa a cobrir os dados da empresa e a logo.
- **Leitura não vê o link** da proposta, porque com ele daria para aprová-la.
- Vendas pode mudar o preço de um item dentro do orçamento, mas não o do catálogo.

## 6. Dados

### 6.1 Tabelas

Todas com RLS `ENABLE` + `FORCE`, `tenant_id` e chaves estrangeiras compostas `(tenant_id, id)`: um orçamento não consegue apontar para o cliente de outra empresa nem se a API errar.

- `customers`: `id`, `tenant_id`, `kind` (`person`, `company`), `name` (1 a 120), `document`, `email`, `phone`, `address` (jsonb), `notes` (até 2.000), `search_text`, `archived_at`, `revision`, `created_at`, `updated_at`; único parcial `(tenant_id, document)`
- `customer_contacts`: `id`, `tenant_id`, `customer_id`, `name`, `role`, `email`, `phone`, `created_at`, `updated_at`
- `catalog_items`: `id`, `tenant_id`, `kind` (`product`, `service`), `code`, `name` (1 a 120), `description` (até 500), `unit` (até 12), `unit_price`, `search_text`, `archived_at`, `revision`, `created_at`, `updated_at`; único parcial `(tenant_id, lower(code))`
- `budget_counters`: `tenant_id` (PK), `last_number`
- `budgets`: `id`, `tenant_id`, `number` (único na empresa), `customer_id`, `title` (1 a 120), `notes` (até 2.000, sai no PDF), `valid_until`, `discount_kind` (`percent`, `amount` ou nulo), `discount_value`, `subtotal`, `discount_total`, `total`, `search_text`, `archived_at`, `created_by`, `revision`, `created_at`, `updated_at`
- `budget_items`: `id`, `tenant_id`, `budget_id`, `position`, `catalog_item_id` (opcional), `name`, `description`, `unit`, `quantity`, `unit_price`, `discount_kind`, `discount_value`, `line_total`
- `proposals`: `id`, `tenant_id`, `budget_id`, `version` (única no orçamento), `status` (`draft`, `sent`, `approved`, `rejected`, `expired`, `canceled`), `title` (1 a 120), `intro` (até 5.000), `terms` (até 10.000), `valid_until`, `document` (jsonb, nulo só no rascunho), `total`, `link_id`, `link_hash` (único), `sent_by`, `sent_at`, `first_viewed_at`, `last_viewed_at`, `closed_at`, `decision_name` (até 80), `decision_note` (até 1.000), `created_by`, `revision`, `created_at`, `updated_at`; únicos parciais por orçamento: um `draft`, e um entre `sent` e `approved`. Numa vencida, `closed_at` é o fim da validade
- `proposal_events`: `id`, `tenant_id`, `proposal_id`, `type`, `actor_user_id`, `ip_hash`, `user_agent`, `created_at`. Só inserção, e só a partir do envio: um rascunho pode ser excluído, e a vida dele fica na auditoria
- `tenant_logos`: `tenant_id` (PK), `image` (PNG de até 512 pixels de lado e 1,5 MB), `updated_at`
- `tenants` ganha `legal_name`, `document`, `email`, `phone`, `address`, `proposal_terms`
- `audit_logs` ganha o índice `(tenant_id, entity_type, entity_id, created_at DESC)`

`search_text` guarda os campos de busca em minúsculas e sem acentos, com `COLLATE "C"`. Assim o índice `(tenant_id, search_text, id)` serve também para a ordem alfabética.

**Diferenças em relação à Etapa 1, e por quê**

| Antes | Agora | Motivo |
|---|---|---|
| `proposal_items` | `proposals.document` | ADR-0019 |
| `proposal_share_links` | `link_id` e `link_hash` na proposta | Um link por vez basta; o histórico fica nos eventos |
| Numeração própria da proposta | Número do orçamento + versão | Um número só na conversa com o cliente |
| Contadores em `tenants` | `budget_counters` | Criar orçamentos não mexe na linha da empresa, que as mudanças de membros travam |
| `budgets.status` (`draft`, `final`, `archived`) | `archived_at` + situação calculada | A proposta é que tem estados. "Final" não bloquearia nada |
| `catalog_items.status` e `archived_at` | Só `archived_at` | Diziam a mesma coisa |
| `currency` em empresas e documentos | Não existe | Só real na v1 (D16). Uma coluna com padrão `BRL` entra depois sem quebrar nada |
| `tenants.timezone` | Horário de São Paulo fixo | Vencimento e painel precisam de um só critério. Configurável quando houver demanda |
| `customer_contacts.is_primary` | Não existe | Nada no produto usaria |
| `version` para concorrência | `revision` | `version` passou a ser a versão da proposta |
| Status `viewed` gravado | Calculado de `first_viewed_at` | Evita dois lugares dizendo a mesma coisa |
| Módulos-fachada `products` e `services` | Um módulo `catalog` | Os dois só repassariam chamadas (ADR-0019) |

### 6.2 O link e o banco

- O contexto de link (`app.token_hash`, ADR-0018) passa a permitir, **só na proposta daquele link**: ler, marcar como vista e responder enquanto estiver enviada e dentro da validade. Também permite inserir os eventos `viewed`, `approved` e `rejected` dela.
- Um gatilho recusa qualquer mudança no conteúdo de uma proposta enviada, venha de onde vier, qualquer saída de um estado final e a exclusão do que não for rascunho. Excluir uma empresa inteira precisará de um caminho próprio, na Etapa 6.
- Nesse contexto não há auditoria nem consulta a membros. A resposta do cliente fica em `proposal_events`. Saber se quem abriu é membro, ou se quem enviou ainda participa, é uma leitura à parte, no contexto daquela pessoa.
- Clientes, orçamentos, eventos e outras propostas não aparecem nesse contexto. A logo aparece, para o documento.
- Ensaiei essas regras no banco de testes, com a proposta de uma empresa, um link vencido, um inventado e uma segunda empresa: todas se comportaram como descrito, inclusive a troca de versão e a exclusão.

### 6.3 No código Rust

- Módulos `customers`, `catalog`, `budgets`, `proposals` e `dashboard`, cada um com `routes`, `service`, `repository` e `dto`, como os da Etapa 4.
- `ProposalLinkTx` abre o contexto do link e só expõe ler, marcar como vista e responder. Não existe caminho do link para o `TenantTx`.
- O cálculo é uma função pura, sem banco nem HTTP, usada pela prévia, pelo salvamento e pela duplicação.
- O gerador de PDF fica num crate separado, que recebe dados e devolve bytes. Não conhece o banco nem a API.

## 7. Cálculo

Decimais exatos (`rust_decimal` e `numeric`), nunca ponto flutuante. Dinheiro com 2 casas, quantidade com até 3 e percentual com até 2. Casas a mais são recusadas, não arredondadas. Na API, todo decimal viaja como texto.

1. Valor bruto do item = quantidade × preço, arredondado a 2 casas.
2. Desconto do item = percentual do bruto, arredondado a 2 casas, ou valor fixo de até o bruto.
3. Total do item = bruto − desconto.
4. Subtotal = soma dos totais dos itens.
5. Desconto geral = percentual do subtotal, arredondado, ou valor fixo de até o subtotal.
6. Total = subtotal − desconto geral.

O arredondamento é o comercial: meio centavo sobe. Exemplo que vira teste: 3 × R$ 33,335 é recusado (3 casas); 1,5 × R$ 33,33 = R$ 49,995 → R$ 50,00; com 10% de desconto, R$ 45,00.

Limites: 200 itens por orçamento, quantidade maior que zero, preço a partir de zero, total de até R$ 999.999.999.999,99. O banco confere de novo que `total = subtotal − discount_total` e que nada é negativo.

## 8. PDF e logo

- **Typst 0.15.1**, versão exata, num crate separado. Uma pesquisa confirmou a escolha da ADR-0007: das opções em Rust avaliadas, é a mais madura que já resolve sozinha tabelas de várias páginas com cabeçalho repetido e PDF acessível.
- **Medir primeiro.** Ninguém publica o tempo de compilação. A primeira tarefa do bloco 4 mede na máquina de desenvolvimento. Se recompilar a API depois de uma mudança comum ficar mais de 30 s mais lento, ou se um PDF com 200 itens passar de 3 s na versão final, paro e apresento a alternativa (`forme-pdf`, mais leve, porém nova e instável).
- O modelo do documento é nosso e fixo. O que a pessoa digita entra só como **dado**, nunca como código do Typst. O gerador não alcança disco, rede nem pacotes, e só conhece a fonte Inter.
- O Typst não permite interromper uma geração. Por isso há limites de itens e de textos, no máximo 2 PDFs ao mesmo tempo e espera de até 5 s, depois 503. A vaga só é liberada quando a geração termina de fato, não quando o pedido desiste.
- Nada é guardado: o PDF é gerado a cada pedido, a partir do orçamento atual ou do documento congelado da proposta. Rascunho de proposta não tem PDF.
- **Logo:** PNG ou JPEG de até 1 MB e 4.000 × 4.000 pixels. O tipo é conferido pelo conteúdo, não pelo nome. A imagem é decodificada com limite de memória, reduzida a no máximo 512 pixels de lado e regravada em PNG, o que descarta metadados e qualquer coisa escondida no arquivo. O servidor do site aceita só 512 KB por padrão e terá esse limite ajustado (`BODY_SIZE_LIMIT`). SVG é recusado, porque pode conter scripts. Fica no banco, com o mesmo isolamento do resto, e sem caminho de arquivo para explorar. É a única parte do documento que não congela: trocar a logo muda também as propostas antigas.

## 9. Segurança

### 9.1 Link da proposta

- Token de 256 bits: HMAC-SHA256 de um identificador sorteado (`link_id`) com a chave `SHARE_LINK_KEY`. O banco guarda só o SHA-256 do token.
- Quem copiar o banco não consegue montar os links sem a chave. Se a chave mudar, os links já enviados continuam abrindo, e "copiar link" passa a pedir a troca.
- O token viaja no corpo das chamadas à API, nunca na URL dela, e não aparece em logs, auditoria nem eventos.
- `noindex`, `Referrer-Policy: strict-origin` e `Cache-Control: private, no-store`.
- O documento mostra do cliente só o **nome e o CNPJ**. O CPF já é gravado nele com máscara (`***.456.789-**`), então nem os dados da página trazem o número inteiro. Endereço, e-mail e telefone dele ficam fora, porque um link pode ser repassado. Vale também para os PDFs.

### 9.2 Limites

| Ação | Limite |
|---|---|
| Páginas públicas de proposta, por IP | O das rotas públicas (120 em 1 min) |
| Responder a uma proposta, por link | 10 em 15 min |
| PDF, por pessoa · por IP no link | 20 · 10 em 1 min |
| Troca de logo, por empresa | 10 em 1 h |
| Clientes · itens de catálogo · orçamentos, por empresa | 10.000 · 5.000 · 20.000, até os planos da Etapa 6 |
| Versões de proposta, por orçamento | 20 |

### 9.3 Entrada, saída e concorrência

- Todos os textos são texto puro com quebras de linha. A tela nunca os interpreta como HTML.
- Alterar cliente, item do catálogo, orçamento ou rascunho envia a `revision` que a pessoa leu. Se outra pessoa mudou antes, a API responde 409, e a tela avisa **sem apagar o que foi digitado**. Enviar a proposta leva as duas: a do rascunho e a do orçamento. Contatos e dados da empresa ficam de fora: vale a última gravação. Visualizações não mudam a `revision`.
- Recurso de outra empresa responde 404, igual a um que não existe.
- Nomes de arquivo dos PDFs são fixos (`orcamento-12.pdf`), sem texto digitado.

### 9.4 Auditoria e histórico

- Toda mudança em clientes, catálogo, orçamentos, propostas e dados da empresa grava auditoria na mesma transação, assim como cada PDF gerado por um membro.
- Nos dados pessoais, a auditoria registra **quais campos** mudaram, nunca os valores. Nos orçamentos, registra o total antes e depois.
- O histórico do orçamento é lido da auditoria. *(Mudou no bloco 1 da Etapa 6: agora tem tabela própria, `budget_events`, pelo mesmo motivo do da proposta. Veja a [especificação da Etapa 6](etapa-6-administracao-e-assinaturas.md).)* O da proposta tem tabela própria, porque o registro do aceite precisa durar tanto quanto a proposta, e a auditoria terá prazo de retenção.

### 9.5 Dados pessoais novos

| Dado | Para quê | Até quando |
|---|---|---|
| Nome, documento e contatos de clientes | Identificar o cliente nos documentos | Até ser excluído; anonimização na Etapa 6 |
| Nome de quem respondeu, motivo, IP protegido e navegador | Prova do aceite | Enquanto a proposta existir |

### 9.6 Riscos aceitos

| Risco | Por quê |
|---|---|
| Quem tiver o link pode aprovar | É a natureza de um link sem login. Ficam registrados nome, data, IP protegido e navegador |
| Um vendedor pode aprovar a própria proposta numa janela anônima | Ele não precisa: pode registrar a resposta com o próprio nome. Se fizer, o registro guarda IP protegido e navegador. Exigir confirmação por e-mail do cliente atrapalharia todos os outros |
| Um PDF que demora não pode ser interrompido | O conteúdo é limitado e só 2 rodam por vez |
| O e-mail de resposta se perde se a API cair | A resposta está no painel e na proposta |

## 10. API

Prefixo `/v1/t/{slug}`. "Membro" é qualquer função.

| Rota | Acesso | Resposta |
|---|---|---|
| `GET /customers?q&kind&archived&page` · `GET /customers/{id}` | Membro | Página · cliente com contatos |
| `POST /customers` · `PUT` e `DELETE /customers/{id}` | `customers.write` | 201 · 200, 204 ou 409 |
| `POST /customers/{id}/archive` · `/restore` | `customers.write` | 204 |
| `POST /customers/{id}/contacts` · `PUT` e `DELETE …/{contact_id}` | `customers.write` | 201 · 200, 204 |
| `/catalog`, com as mesmas rotas (sem contatos) | Membro · `catalog.write` | Iguais às de clientes |
| `GET /budgets?q&customer&state&page` · `GET /budgets/{id}` · `GET /budgets/{id}/history` | Membro | Página · orçamento com itens · eventos |
| `POST /budgets` `{customer_id, title}` · `PUT` e `DELETE /budgets/{id}` | `budgets.write` | 201 · 200, 204 ou 409 |
| `POST /budgets/preview` `{items, discount}` | `budgets.write` | Totais por item e gerais; não grava nada |
| `POST /budgets/{id}/duplicate` · `/archive` · `/restore` | `budgets.write` | 201 · 204 |
| `POST /budgets/{id}/proposals` | `proposals.write` | 201 com o rascunho, ou 409 |
| `GET /proposals?q&state&page` · `GET /proposals/{id}` | Membro | Página · proposta com eventos, **sem o link** |
| `PUT` e `DELETE /proposals/{id}` | `proposals.write` | Só rascunho; senão 409 |
| `POST /proposals/{id}/send` `{revision, budget_revision}` | `proposals.write` | `{url}`, ou 409 se algo mudou |
| `GET` e `POST /proposals/{id}/link` | `proposals.write` | `{url}`; o `POST` troca o link |
| `POST /proposals/{id}/answer` `{decision, note}` · `/cancel` | `proposals.write` | 204 ou 409 |
| `GET /budgets/{id}/pdf` · `GET /proposals/{id}/pdf` | Membro | `application/pdf` |
| `GET /dashboard?period` | Membro | Indicadores, série e atividades |
| `GET` e `PUT /profile` | Membro · `tenant.update` | Dados da empresa |
| `GET`, `PUT` e `DELETE /logo` | Membro · `tenant.update` | Imagem · 204 |

Rotas públicas, com o token no corpo:

| Rota | Resposta |
|---|---|
| `POST /v1/public/proposals/open` | Documento e situação; se venceu, só empresa, número e data; 404 igual para link trocado, cancelado ou inventado |
| `POST /v1/public/proposals/viewed` | 204 |
| `POST /v1/public/proposals/answer` `{decision, name, note}` | 200, ou 409 se já foi respondida ou venceu |
| `POST /v1/public/proposals/pdf` · `/logo` | Arquivo, ou 404 se venceu ou não vale mais |

## 11. Telas

| Rota | Conteúdo |
|---|---|
| `/t/[slug]` | Painel |
| `/t/[slug]/clientes`, `/novo`, `/[id]`, `/[id]/editar` | Lista com busca e filtros, cadastro, página do cliente |
| `/t/[slug]/catalogo`, `/novo`, `/[id]` | Lista, cadastro e edição |
| `/t/[slug]/orcamentos`, `/novo`, `/[id]` | Lista, início e editor com histórico |
| `/t/[slug]/propostas`, `/[id]` | Lista; rascunho para editar, ou documento com link e histórico |
| `/t/[slug]/configuracoes` | Ganha dados da empresa e logo |
| `/p/[token]` | Proposta para o cliente |

- **Menu:** Início, Clientes, Catálogo, Orçamentos, Propostas, Membros e Configurações.
- **Proposta como documento:** folha com proporção de papel no computador e largura total no celular; logo e nome da empresa no topo, itens em tabela que vira lista no celular, total em destaque. No celular, Aprovar e Recusar ficam sempre ao alcance do polegar. Tema claro sempre, como papel.
- **Editor de orçamento:** tabela no computador e itens empilhados no celular. Adicionar, reordenar (botões de subir e descer) e remover funcionam pelo teclado.
- **Escolha de cliente e de item:** campo com busca, usando o Combobox do `bits-ui`, já instalado.
- **Sem JavaScript** funcionam listas, cadastros e a proposta pública, inclusive aprovar. O editor de orçamento precisa de JavaScript e avisa quando ele falta.
- **TanStack Query não entra.** Só três telas buscam dados depois de abertas (cliente, item e prévia), e uma função pequena, com espera de 300 ms e cancelamento do pedido anterior, resolve.

## 12. Requisitos não funcionais

- WCAG 2.2 AA nos dois temas, em todas as telas novas, a partir de 375 px.
- `/p/[token]` abaixo de 100 KB de JavaScript inicial (gzip), como as outras páginas públicas. O gráfico do painel só é carregado quando aparece.
- No banco, com 10 mil clientes: busca e listas em até 50 ms. No ensaio, a busca levou 7 ms, a primeira página 0,1 ms e a última 31 ms.
- Painel em até 100 ms no banco, com 20 mil orçamentos. Prévia de 200 itens em até 50 ms na API.

## 13. Entrega em quatro blocos

Cada bloco tem API, telas, testes, documentação de segurança e revisão independente. Para ir mais rápido, sem compilar em paralelo: enquanto um bloco passa pelos testes de ponta a ponta, o código é revisado e o plano do bloco seguinte é rascunhado.

### Bloco 1 — Clientes e catálogo

**Pronto quando**
- [x] Dá para cadastrar, buscar sem acento, filtrar, editar, arquivar e excluir clientes e itens, também sem JavaScript (`customers.rs`, `customer_changes.rs`, `catalog.rs`, `tests/accounts/customers.e2e.ts`, `tests/accounts/catalog.e2e.ts`)
- [x] CPF e CNPJ inválidos são recusados, inclusive CNPJ com letras, e um documento repetido na empresa também (`shared/tax_id.rs`, `customers.rs`, `customer_changes.rs`)
- [x] Duas pessoas editando o mesmo cadastro: a segunda é avisada e não perde o que digitou (`customer_changes.rs`, `catalog.rs`, `tests/accounts/customers.e2e.ts`, `tests/accounts/catalog.e2e.ts`)
- [x] A busca e a lista ficam dentro da meta da seção 12 com 10 mil clientes (medido no banco: [resultados](../security/security-test-results.md))
- [x] Vendas não muda o catálogo, e Leitura não muda nada (`access.rs`, `catalog.rs`, `tests/accounts/customers.e2e.ts`)
- [x] Nenhum acesso entre empresas, pela API e direto no banco (`customers.rs`, `customer_contacts.rs`, `catalog.rs`, `tenant_isolation.rs`, `records_schema.rs`)

### Bloco 2 — Orçamentos
Editor, cálculo, numeração, duplicação e histórico. As regras que dependem de propostas entram no bloco 3.

**Pronto quando**
- [x] Os exemplos da seção 7 e os casos de borda (meio centavo, desconto de 100%, 200 itens, total máximo) têm teste (testes unitários de `calc.rs`, `budget_preview.rs`)
- [x] A prévia e o valor gravado são sempre iguais (`budget_changes.rs`)
- [x] Mudar o catálogo não altera um orçamento existente (`budget_changes.rs`, `tests/accounts/budgets.e2e.ts`)
- [x] Dois orçamentos criados ao mesmo tempo recebem números diferentes (`budgets.rs`)
- [x] Um orçamento não aceita cliente nem item de outra empresa (`budgets.rs`, `budget_changes.rs`, `budgets_schema.rs`)
- [x] O editor funciona só com o teclado e a 375 px (`tests/accounts/budgets.e2e.ts`)
- [x] Recarregar a página, ou entrar de novo depois de a sessão vencer, devolve o que estava sendo digitado (`editor.svelte.spec.ts`, `tests/accounts/budgets.e2e.ts`)
- [x] Duplicar copia itens e descontos para um número novo (`budget_changes.rs`, `tests/accounts/budgets.e2e.ts`)

### Bloco 3 — Propostas
Propostas, link, página do cliente e os dados da empresa (4.6), sem a logo.

**Pronto quando**
- [x] Do orçamento ao aceite, num navegador de teste, com o cliente numa janela sem sessão (`tests/accounts/proposals.e2e.ts`)
- [x] Uma proposta enviada não muda, nem direto no banco (`proposals_schema.rs`, `proposal_changes.rs`)
- [x] Direto no banco, o contexto do link só lê e responde à própria proposta (`proposals_schema.rs`, `tenant_isolation.rs`)
- [x] Link trocado, cancelado e inventado recebem a mesma resposta; vencido não aceita aprovação (`proposal_link.rs`, `tests/accounts/proposals.e2e.ts`)
- [x] Aprovar duas vezes, ou aprovar enquanto a empresa envia outra versão, tem um só resultado (`proposal_link.rs`)
- [x] Se o orçamento mudou depois do envio, a aprovação trava e mostra o conteúdo aprovado, e a duplicação parte dele (`budget_proposals.rs`, `tests/accounts/proposals.e2e.ts`)
- [x] Um orçamento alterado por outra pessoa durante a conferência não é enviado sem nova conferência (`proposal_changes.rs`, `tests/accounts/proposals.e2e.ts`)
- [x] Uma proposta vencida não entrega valores nem PDF pelo link (`proposal_link.rs`, `tests/accounts/proposals.e2e.ts`; o PDF só existe no bloco 4, que repete a prova)
- [x] O link copiado de novo é o mesmo que o cliente recebeu (`proposal_changes.rs`)
- [x] CPF do cliente não aparece inteiro em nenhuma resposta pública, e o e-mail de resposta não leva texto do cliente (`document.rs`, `proposal_link.rs`)
- [x] Prévia do WhatsApp não conta como visualização; membro da empresa não responde pelo link (`proposal_link.rs`, `count-view.svelte.spec.ts`, `tests/accounts/proposals.e2e.ts`)
- [x] O token não aparece em logs, auditoria nem eventos, e quem tem a função Leitura não o recebe (`tests/logs.rs`, `proposal_link.rs`, `proposal_changes.rs`, `proposals.rs`, `tests/accounts/proposals.e2e.ts`)

### Bloco 4 — PDF, logo e painel

**Pronto quando**
- [x] A medição do Typst está registrada e dentro dos limites da seção 8 ([resultados](../security/security-test-results.md))
- [x] O PDF de 200 itens repete o cabeçalho da tabela em cada página (`crates/documents/src/tests.rs`)
- [x] Texto que parece código do Typst sai impresso como foi digitado (`crates/documents/src/tests.rs`)
- [x] Ninguém exporta documento de outra empresa (`pdf.rs`, `proposal_link.rs`)
- [x] Arquivo disfarçado de imagem, SVG e imagem gigante são recusados (testes unitários de `tenants/logo.rs`, `tenant_logo.rs`)
- [x] Cada indicador do painel tem teste com a definição da seção 4.7, inclusive versão vencida seguida de aprovada (`dashboard.rs`, `tests/accounts/dashboard.e2e.ts`)
- [x] Os limites de PDF da seção 9.2 e as metas da seção 12 foram medidos (`pdf.rs`, `proposal_link.rs`; [resultados](../security/security-test-results.md)). O painel de 12 meses passou da meta por 1 ms, com 20 mil orçamentos
- [x] `api seed-demo` cria clientes, orçamentos e propostas, todos identificados como demonstração (`seed_demo.rs`)

## 14. Testes

- Os mesmos moldes da Etapa 4: banco `app_test` único, API como `app_user`, ponta a ponta com API e banco reais em `app_e2e`.
- Os testes que percorrem todas as rotas e todas as tabelas já cobrem as novas; as listas esperadas crescem junto.
- O cálculo tem testes de exemplo e de propriedade: total nunca negativo, e nenhum centavo perdido entre a soma dos itens e o subtotal.
- Uma proposta enviada não aceita mudar a data, então os testes de vencimento já a inserem vencida.
- Cada proteção nova é quebrada de propósito uma vez, para confirmar que um teste percebe.

## 15. Dependências novas

| Pacote | Bloco | Uso |
|---|---|---|
| `rust_decimal` | 1 | Preços e cálculo exatos. Já é usada pelo SQLx; passa a ser direta |
| `typst`, `typst-pdf` 0.15.1 | 4 | PDF. Cerca de 90 MB de bibliotecas |
| `image` (só PNG e JPEG) | 4 | Conferir e regravar a logo |
| Fonte Inter em arquivo próprio para PDF | 4 | Licença OFL; o arquivo do site não serve para PDF |

Os blocos 1 a 3 não baixam nada. No bloco 3, a configuração ganha `SHARE_LINK_KEY`, obrigatória em produção. Em desenvolvimento, uma chave é sorteada uma vez e gravada no `.env`, para os links continuarem copiáveis depois de reiniciar a API. O `cargo deny` deve avisar sobre duas bibliotecas de fontes sem manutenção usadas pelo Typst; a exceção, se necessária, será documentada no bloco 4.

## 16. Decisões tomadas

1. **A proposta usa o número do orçamento**, com versões: Proposta 12, versão 2 (4.4).
2. **A empresa pode registrar a resposta** quando o cliente aprova por telefone ou WhatsApp, e o histórico diz quem registrou (4.4). É um acréscimo.
3. **Todos da empresa veem todos os clientes e propostas**, e só Dono e Administrador mudam o catálogo (seção 5).
4. **Quem tem a função Leitura não vê o link** da proposta, porque com ele daria para aprová-la (seção 5).
5. **Depois de aprovada a proposta, o orçamento trava** e mostra o que foi aprovado. Para mudar, duplica-se. Não dá para desfazer uma aprovação (4.3).
6. **O documento não mostra endereço, e-mail nem telefone do cliente**, e mascara o CPF dele. O CPF da empresa aparece, se for preenchido (4.6 e 9.1).
7. **Na taxa de conversão, cada orçamento conta uma vez**, pela última versão enviada (4.7).
8. **Link vencido diz que venceu**, em vez da mensagem genérica prevista na Etapa 1. Só quem tem o link vê isso (4.5).
9. **Horário de São Paulo e real** para todas as empresas nesta versão (6.1).
