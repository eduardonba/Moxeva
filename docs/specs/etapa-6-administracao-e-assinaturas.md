# Etapa 6 — Planos, administração da plataforma, auditoria e dados pessoais

- **Status:** **aprovada em 2026-12-29**, com as 10 recomendações da seção 18. A aprovação cobre a especificação e **não libera código**: o plano de cada bloco é aprovado antes. Bloco 1: programado, conferido e aprovado em 2026-12-30 ([plano](../planning/etapa-6-bloco-1-plano.md)). Bloco 2: programado, conferido e aprovado em 2026-12-31 ([plano](../planning/etapa-6-bloco-2-plano.md), [relatório](../planning/etapa-6-bloco-2-decisoes-e-pendencias.md)). Bloco 3: [plano](../planning/etapa-6-bloco-3-plano.md) aprovado em 2026-12-31, com as cinco recomendações, e programado no mesmo dia; falta aplicar no computador de desenvolvimento e a conferência ([relatório](../planning/etapa-6-bloco-3-decisoes-e-pendencias.md))
- **Base:** relatório da Etapa 1, seções 5, 7 e 9 ([etapa-1-relatorio-de-planejamento.md](../planning/etapa-1-relatorio-de-planejamento.md)); especificações da [Etapa 4](etapa-4-seguranca-e-autenticacao.md) e da [Etapa 5](etapa-5-modulos-comerciais.md); [modelo de ameaças](../security/threat-model.md), seção 3.5; ADR-0008, ADR-0009, ADR-0018 e ADR-0019
- **Depende de:** bloco 4 da Etapa 5 concluído. Conferido em 2026-12-30: PDF, logo e painel já foram enviados, com os testes deles, na API (`ae057db`) e no site (`5228ff2`). Faltam as Tarefas 9 (demonstração, ponta a ponta e medições) e 10 (documentação e revisão) do [plano dele](../planning/etapa-5-bloco-4-plano.md)
- **Muda decisões anteriores:** pede uma ADR nova, a 0020, sobre o acesso da administração e a exclusão de dados. As contradições estão na seção 4

**Só quer ver o que foi decidido?** Vá direto à [seção 18](#18-decisões-tomadas).

## 1. Intenção

Preparar o Moxeva para ter clientes de verdade: **planos com limites que valem, um lugar para a administração da plataforma cuidar das empresas sem ver os negócios delas, um histórico do que cada um fez, e um jeito de sair levando ou apagando os próprios dados**.

Nada é cobrado nesta etapa. A assinatura é simulada, e a tela diz isso.

## 2. Objetivos, não objetivos e antiobjetivos

**Objetivos**
- Três planos, com limites de pessoas, clientes e propostas por mês, conferidos na API.
- Assinatura simulada, que o Dono troca sozinho.
- Área de administração da plataforma, separada do resto e com registro de tudo o que se faz nela.
- Tela de auditoria para a empresa.
- Prazos de guarda definidos e cumpridos pelo sistema.
- Excluir empresa, inclusive com proposta enviada, e excluir conta.
- Exportar dados, anonimizar um cliente e trocar o e-mail da conta.

**Não objetivos**
- Cobrança real, cartão, nota fiscal, período de teste, inadimplência, cupom e plano anual.
- O administrador da plataforma ver clientes, valores ou propostas, ou entrar como se fosse outra pessoa.
- Segundo fator de login (MFA). É recomendado como condição para usar a administração na internet (seção 4, item 5).
- Funções personalizadas e limites de catálogo ou de orçamentos por plano.
- Importar planilhas. Exportar entra só para os próprios dados.
- Excluir sozinho contas ou empresas paradas.
- Envio real de e-mail e hospedagem, que continuam na Etapa 7.

**Antiobjetivos (fracasso mesmo que funcione)**
- Limite que só existe na tela.
- Apagar ou esconder dados de alguém porque o plano diminuiu.
- Um administrador da plataforma agir sem deixar rastro.
- Uma exclusão que leva dados de outra empresa, ou que acontece por engano.
- Dizer que algo foi apagado quando ficou uma cópia que a pessoa não conhece.
- Alguém achar que está sendo cobrado.

## 3. Abordagens consideradas

| Decisão | Opções | Escolha e motivo |
|---|---|---|
| Quem tem o plano | A pessoa · a empresa | **A empresa**, como na Etapa 1. A equipe e os clientes são dela |
| Troca de plano no fim do mês | Tarefa agendada · calcular na leitura | **Calcular na leitura**. Se a API estiver parada na virada, o plano certo vale do mesmo jeito |
| Limite com pedidos simultâneos | Contar sem trava, como hoje · travar a linha da assinatura | **Travar**. Os tetos de hoje "podem passar por poucas unidades"; num plano com 2 pessoas, uma a mais aparece |
| Banco da administração | Mesma conexão da API · conexão própria | **Própria**, com a role `app_admin`, que já existe e hoje não tem privilégio em tabela nenhuma |
| Entrada na administração | Mesma sessão · sessão separada e curta | **Separada** (ADR-0009). Uma sessão comum roubada não abre a administração |
| Excluir empresa | Na hora · com espera · só esconder | **Com espera de 30 dias**. Na hora não tem volta; esconder não é excluir |
| Apagar uma proposta enviada | Tirar a proteção · abrir uma exceção | **Exceção estreita**: só quando a empresa inteira é excluída, com o prazo vencido e conferido pelo próprio banco |
| Histórico do orçamento | Continuar lendo da auditoria · tabela própria | **Tabela própria**, `budget_events`. A auditoria passa a ter prazo, e o histórico não pode sumir com ela |

## 4. Contradições encontradas e o lado recomendado

| # | O que não combina | Recomendação |
|---|---|---|
| 1 | A Etapa 4 (seção 4.5) diz que o limite de 5 empresas por Dono vira limite do plano. Na Etapa 1, a assinatura é **por empresa**, e um plano da empresa não limita quantas empresas a pessoa tem | Manter 5 por pessoa, fora dos planos, como teto contra abuso |
| 2 | A Etapa 1 limita pessoas, clientes e propostas por mês. A Etapa 5 (9.2) põe clientes, itens e orçamentos "até os planos" | Usar os três da Etapa 1. Os tetos técnicos de hoje (10.000 clientes, 5.000 itens, 20.000 orçamentos) continuam iguais para todos |
| 3 | A ADR-0008 dá ao `app_admin` só leitura. A administração precisa trocar plano, suspender e gravar auditoria | Leitura mínima, coluna por coluna, mais essas poucas escritas. Registrar na ADR-0020 |
| 4 | A ADR-0009 prevê 30 minutos e 8 horas para administradores. O código tem uma sessão só, de 7 e 30 dias | Sessão administrativa à parte, com os prazos da ADR |
| 5 | MFA está "fora da v1" e, ao mesmo tempo, "prioritário" para administradores (Etapa 1); o modelo de ameaças diz "6+" | Fora desta etapa. **Condição para ligar a administração em produção**, na Etapa 7 |
| 6 | A Etapa 1 apaga sessões vencidas "após 30 dias". O código apaga assim que vencem, de hora em hora | Manter o código: guarda menos |
| 7 | "Orçamentos e propostas nunca são apagados depois de enviados" (Etapa 1), e o banco recusa. A mesma Etapa 1 pede exclusão de dados | A regra vale enquanto a empresa existir. Excluir a empresa inteira tem caminho próprio (5.4) |
| 8 | A auditoria terá prazo de 1 ano, mas o histórico do orçamento é lido dela | Tabela `budget_events` |
| 9 | "Um convite não é apagado" ([modelo de dados](../architecture/modelo-de-dados.md)), mas ele já some junto com a conta de quem convidou | Dar prazo aos convites encerrados e corrigir o documento |
| 10 | Auditoria "configurável" (Etapa 1) enfraquece uma regra que o banco deve garantir | Prazo fixo de 1 ano, igual para todos |
| 11 | A Etapa 1 lista os estados `trialing` e `past_due`. Sem cobrança, nada os causaria | Não criar agora |
| 12 | A Etapa 1 planeja a exportação aqui; a Etapa 5 lista planilhas como não objetivo dela | Exportar os próprios dados em CSV. Importar continua fora |

## 5. Regras de cada parte

### 5.1 Planos e assinatura simulada

Aprovados em 2026-12-29. Os preços são provisórios:

| | Grátis | Profissional | Equipe |
|---|---|---|---|
| Pessoas | 2 | 5 | 20 |
| Clientes ativos | 50 | 1.000 | 10.000 |
| Propostas por mês | 10 | 100 | Sem limite do plano |
| Preço mensal mostrado | R$ 0 | R$ 39 | R$ 99 |

**O que conta**
- **Pessoas:** membros mais convites em aberto. Confere ao convidar, ao reenviar um convite vencido e, de novo, quando a pessoa aceita.
- **Clientes ativos:** os não arquivados. Confere ao criar e ao desarquivar.
- **Propostas por mês:** orçamentos cujo **primeiro** envio foi neste mês, no horário de São Paulo. Enviar a versão 2 não gasta outra. Cancelar não devolve.

**Troca de plano**
- Toda empresa começa no Grátis, inclusive as que já existirem.
- Só o Dono troca. **Subir vale na hora.** **Descer vale no dia 1º do mês seguinte**, e até lá dá para desistir. Não existe "cancelar" à parte: é descer para o Grátis.
- Como nada é cobrado, qualquer Dono pode escolher o plano maior. A tela diz, no topo e no botão: "Assinatura de demonstração. Nada será cobrado."

**Acima do limite**
- Ao tentar passar, a ação é recusada com uma explicação: o limite, o uso atual e quem pode mudar o plano. O que foi digitado não se perde.
- Se o plano diminuiu e a empresa ficou acima dele, **nada é apagado, bloqueado nem escondido**. Ler e editar continuam; só não se acrescenta até voltar ao limite.
- Quem aceita um convite sem haver vaga vê que a empresa está sem vagas e que deve falar com quem convidou.
- Os limites não valem para trás nem interrompem uma proposta já enviada: o cliente sempre consegue responder.

### 5.2 Administração da plataforma

**Quem entra**
- O administrador é uma conta comum que recebeu o acesso **por um comando no servidor**. Não existe tela nem rota que dê esse acesso. O mesmo comando retira.
- Quem não é administrador recebe "página não encontrada", igual a um endereço que não existe.
- Para entrar, digita a senha de novo. Isso abre uma sessão só da administração: 30 minutos sem uso, 8 horas no total. Ela termina junto com a sessão comum e assim que o acesso é retirado.
- Sem a configuração do banco da administração (`ADMIN_DATABASE_URL`), a área não existe.

**O que vê:** lista de empresas com nome, endereço no Moxeva, data de criação, plano, uso de cada limite, situação (normal, suspensa, em encerramento) e nome e e-mail dos Donos. E o registro das ações da própria administração.

**O que não vê, nem pelo banco:** clientes, orçamentos, propostas, valores, documentos, senhas e a auditoria das empresas.

**O que faz:** trocar o plano de uma empresa, na hora; suspender, com um motivo de uma lista fixa (abuso, segurança, pedido judicial, outro); e reativar.

**Rastro**
- Toda ação e toda abertura da página de uma empresa ficam registradas, com quem fez.
- Trocar plano, suspender e reativar aparecem também na auditoria da empresa, como "Moxeva", sem o nome do administrador.

**Empresa suspensa**
- Os membros entram, leem e exportam, com um aviso e o motivo. Toda mudança é recusada, menos sair da empresa e pedir o encerramento.
- Os links de proposta param de abrir, com a mesma mensagem do link que não vale mais.
- A exclusão definitiva espera a suspensão acabar.

### 5.3 Auditoria da empresa

- Tela em Configurações, para Dono e Administrador: o que aconteceu, quem fez e quando, do mais novo para o mais antigo, 25 por vez, com um botão "Mais antigas". Sem total nem números de página, para continuar rápida com muitos registros.
- Filtros por pessoa, assunto (empresa, equipe, clientes, catálogo, orçamentos, propostas) e período.
- Cada linha é uma frase em português: "Ana mudou telefone e endereço do cliente Padaria Sol." O nome do cliente ou do item é o atual, lido do cadastro na hora, e não fica guardado na auditoria. Ela guarda **quais campos** mudaram num cliente, nunca os valores, e a tela não promete mais do que isso.
- Se o registro ainda existe, a linha leva a ele. Uma ação que a tela não conhece aparece como "Outra ação", sem quebrar a página.
- Endereço de rede (IP) e navegador não aparecem. Logins e trocas de senha são da pessoa, e não da empresa: também não aparecem.

### 5.4 Excluir empresa

1. Só o Dono pede. A tela mostra o que será apagado, oferece exportar antes e pede o nome da empresa e a senha.
2. A empresa **fecha na hora** e entra em 30 dias de espera. Os Donos veem só a data, o botão de cancelar e a exportação; os demais veem que ela está em encerramento. Os links param. Todos os Donos recebem um e-mail.
3. Qualquer Dono pode cancelar até o fim do prazo, e tudo volta como estava, inclusive os links.
4. Vencido o prazo, uma tarefa de hora em hora apaga tudo de uma vez: ou tudo, ou nada. Membros, convites, clientes, catálogo, orçamentos, propostas **aprovadas inclusive**, logo e assinatura.
5. Fica só a auditoria, até cada linha completar 1 ano. Ela não tem dados de clientes, mas `tenant.updated` guarda nomes antigos da empresa, e ninguém a lê pela aplicação.

As contas das pessoas continuam. O endereço da empresa fica livre para outra. Cópias de segurança, quando existirem (Etapa 7), guardam os dados até vencerem, e a tela dirá isso.

### 5.5 Excluir conta

- Na página da conta, com a senha. É **imediata e sem volta**.
- É recusada enquanto a pessoa for a única Dona de uma empresa: antes, ela passa a função a alguém ou pede o encerramento. Se a empresa já está em encerramento, pode excluir a conta, com o aviso de que ninguém mais poderá cancelar. Se estiver suspensa, não pode.
- Também é recusada para quem administra a plataforma, até o acesso ser retirado.
- A pessoa sai de cada empresa, com registro, e os convites em aberto que enviou são cancelados. O que ela criou **fica na empresa**, e o nome dela vira "Alguém que saiu", como a tela já faz hoje quando o nome não existe.
- O mesmo e-mail pode criar outra conta depois, sem nenhuma ligação com a antiga.

Hoje isso precisa mesmo de regra: no ensaio, excluir direto no banco a conta da única Dona passou, e a empresa ficou sem ninguém no comando.

### 5.6 Trocar o e-mail da conta

- Pede a senha e o e-mail novo. O endereço novo recebe um link de uso único, que só vale com a mesma conta conectada. Até confirmar, nada muda.
- A resposta é a mesma se o e-mail novo já tiver conta, para não revelar quem usa o Moxeva.
- Ao confirmar: o endereço antigo recebe um aviso, as outras sessões são encerradas e os links de senha pendentes perdem o valor.

### 5.7 Exportar

- **Meus dados**, em JSON: conta, empresas e funções, sessões abertas e registros da própria conta.
- **Dados da empresa**, em CSV, um arquivo por assunto: clientes com contatos, catálogo, orçamentos com itens, propostas com a resposta. Só Dono e Administrador. Funciona também com a empresa suspensa e, para Donos, em encerramento.
- Textos que uma planilha entenderia como fórmula saem neutralizados. Cada exportação fica na auditoria.

### 5.8 Anonimizar um cliente

Um cliente sem orçamento já pode ser excluído. Para os outros, Dono e Administrador ganham **Anonimizar**, sem volta:

- Nome vira "Cliente anonimizado". Documento, e-mail, telefone, endereço, observações e contatos são apagados. O cliente fica arquivado e não pode ser editado nem desarquivado.
- Se houver proposta esperando resposta, é preciso cancelá-la antes.
- Nas propostas **recusadas, vencidas e canceladas**, o nome e o documento do cliente, o nome de quem respondeu e o motivo também são apagados.
- As **aprovadas ficam como estão**, porque são o registro do aceite. O link antigo deixa de abrir e não pode mais ser copiado.
- A tela avisa o que **não** é limpo sozinho: o que alguém escreveu em títulos, observações, itens, apresentação e condições; e o IP protegido e o navegador nos eventos da proposta.

### 5.9 Prazos de guarda

| Dado | Hoje | Proposta |
|---|---|---|
| Sessões e links de senha ou cadastro | Apagados ao vencer | Igual |
| Auditoria | Para sempre; o banco recusa apagar | 1 ano, depois apagada sozinha |
| Convites aceitos, cancelados ou vencidos | Para sempre | 90 dias depois de encerrados |
| Clientes, orçamentos, propostas e seus históricos | Enquanto a empresa existir | Igual, ou até excluir ou anonimizar |
| Empresa em encerramento | Não existe | 30 dias |

## 6. Permissões

Quatro novas, além das oito de hoje:

| Permissão | Dono | Administrador | Vendas | Leitura | Para quê |
|---|:-:|:-:|:-:|:-:|---|
| `billing.manage` | ✓ | | | | Trocar o plano |
| `tenant.delete` | ✓ | | | | Pedir e cancelar o encerramento |
| `audit.read` | ✓ | ✓ | | | Ver a auditoria |
| `data.manage` | ✓ | ✓ | | | Exportar dados da empresa e anonimizar clientes |

- Todo membro vê o plano e o uso, porque todos podem esbarrar no limite.
- Vendas já lê todos os clientes, mas não os baixa de uma vez. Isso dificulta, e não impede, levar a lista ao sair.
- **Administrador da empresa** e **administrador da plataforma** são coisas diferentes. Na tela, a segunda se chama sempre "Administração do Moxeva".

## 7. Dados

### 7.1 Tabelas

- `plans`: `key` (PK), `name`, `price_monthly`, `max_members`, `max_customers`, `max_proposals_month` (nulo = sem limite), `position`. Sem RLS, só leitura para a API: é um catálogo igual para todos
- `subscriptions`: `tenant_id` (PK), `plan_key`, `next_plan_key`, `next_plan_on` (um dia), `provider` (`simulated`), `created_at`, `updated_at`. Uma função do banco diz qual plano vale agora
- `platform_admins`: `user_id` (PK), `granted_at`. A API só lê; quem grava é o comando, com a role dona das tabelas
- `platform_sessions`: `token_hash` (PK), `user_id`, `session_id` (some junto com a sessão comum), `created_at`, `last_seen_at`, `expires_at`. Só o `app_admin` acessa
- `tenant_blocks`: `tenant_id`, `kind` (`suspended`, `closing`), `since`, `until`, `reason`; PK `(tenant_id, kind)`. As duas situações podem existir juntas
- `budget_events`: `id`, `tenant_id`, `budget_id`, `type`, `actor_user_id`, `changes`, `created_at`. Só inserção, sem IP, e some com o orçamento. A migration copia os eventos que já existem na auditoria
- `customers` ganha `anonymized_at`
- `auth_tokens` ganha a finalidade `email_change`, com a pessoa **e** o e-mail novo. Hoje o banco aceita só um dos dois

Todas as tabelas de empresa com RLS `ENABLE` + `FORCE`.

**Diferenças em relação à Etapa 1:** limites em colunas, e não em `jsonb`, para o banco conferir o tipo; `current_period_*`, `provider_ref`, `status` e `is_active` ficam de fora porque nada os usaria sem cobrança; `granted_by` também, porque quem concede é o servidor.

### 7.2 Regras garantidas pelo banco

- **Quarto contexto, de limpeza,** ao lado de empresa, pessoa e link (ADR-0018). Só enxerga o que já venceu: empresas a excluir, auditoria com mais de 1 ano e convites antigos. Ele acha a empresa; quem apaga é o contexto dela.
- **Excluir empresa, proposta enviada ou evento de proposta** só passa com o encerramento vencido e sem suspensão. A conferência é repetida depois de travar a linha, para não apagar o que acabou de ser cancelado.
- **A empresa** só cria e desfaz o próprio encerramento, nunca com menos de 30 dias, e não tira uma suspensão. **O `app_admin`** só cria e desfaz suspensões.
- **`app_admin`** recebe privilégio coluna por coluna. Conta clientes sem poder ler o nome deles.
- **Na auditoria**, a API comum não grava ações `platform.*`, e a administração só grava e lê essas. A empresa lê apenas troca de plano, suspensão e reativação dela.
- **Numa proposta enviada**, a única mudança nova é trocar os dados do cliente pelo texto fixo, se ela não estiver aprovada e o cliente já estiver anonimizado. Todas as proteções atuais continuam.
- **Excluir conta** só passa para a própria pessoa e sem vínculo com empresa.

### 7.3 O que foi ensaiado

Num PostgreSQL 18.7 temporário, já apagado, com todas as migrations atuais e duas empresas.

| Ensaiado, com o resultado esperado | Não ensaiado |
|---|---|
| Excluir a empresa A inteira pela role da API; B intacta e a auditoria de A preservada | Limite do plano com pedidos simultâneos |
| Recusas: sem pedido, antes do prazo, suspensa, prazo encurtado, suspensão retirada pelo Dono | Cópia do histórico para `budget_events` (ensaiada depois, no [plano do bloco 1](../planning/etapa-6-bloco-1-plano.md#ensaio-no-banco)) |
| Auditoria com mais de 1 ano sai só pela limpeza; mais nova, nunca | Sessão administrativa e comando que concede o acesso |
| `app_admin` conta clientes, mas não lê nomes, propostas nem senhas | Prazo dos convites e leitura dos registros da própria conta |
| Anonimizar uma recusada passa; mexer no total ou numa aprovada, não | Troca de e-mail |
| Excluir a conta de outra pessoa, ou com vínculo, é recusado | Tempo para excluir uma empresa grande |

O ensaio usou uma versão simplificada da proteção das propostas. A definitiva acrescenta as exceções à atual (`guard_proposal`), sem tirar nada, e precisa passar por todos os testes que já existem.

## 8. API

Prefixo `/v1/t/{slug}`, menos onde indicado.

| Rota | Acesso | Resposta |
|---|---|---|
| `GET /subscription` | Membro | Plano, uso, limites e troca marcada |
| `PUT /subscription` `{plan}` · `DELETE /subscription/next` | `billing.manage` | 200 · 204 (desiste da descida) |
| `GET /audit?actor&subject&from&to&before` | `audit.read` | Página de eventos |
| `POST /closing` `{name, password}` · `DELETE /closing` | `tenant.delete` | 200 com a data · 204 |
| `GET /export/{customers,catalog,budgets,proposals}` | `data.manage` | `text/csv` |
| `POST /customers/{id}/anonymize` `{revision}` | `data.manage` | 204, ou 409 com proposta em aberto |
| `GET /v1/plans` | Sessão | Planos |
| `GET /v1/account/export` | Sessão | JSON |
| `POST /v1/account/delete` `{password}` | Sessão | 204, ou 409 com as empresas que impedem |
| `POST /v1/account/email` `{password, email}` · `/email/confirm` `{token}` | Sessão | 202 sempre igual · 204 |

Administração, em grupo de rotas separado, com o acesso `platform` declarado no OpenAPI:

| Rota | Resposta |
|---|---|
| `POST` e `DELETE /v1/admin/session` | Abre, com a senha, e encerra |
| `GET /v1/admin/tenants?q&plan&state&page` · `GET …/{id}` | Página · empresa |
| `PUT …/{id}/plan` `{plan}` | 200 |
| `PUT …/{id}/suspension` `{reason}` · `DELETE …/{id}/suspension` | 204 |
| `GET /v1/admin/audit?page` | Registros `platform.*` |

- Erros próprios: `plan-limit` (409, com limite e uso), `tenant-suspended` e `tenant-closing` (403).
- Suspensão e encerramento são conferidos **no mesmo ponto que já confere a permissão**, para uma rota nova não esquecer.
- O proxy do navegador (`/api/*`) hoje repassa qualquer caminho e os cookies. Passa a recusar `/v1/admin`: só as telas da administração, no servidor do site, falam com ela.

## 9. Telas

| Rota | Conteúdo |
|---|---|
| `/t/[slug]/configuracoes/plano` | Plano, uso de cada limite, comparação e troca |
| `/t/[slug]/configuracoes/auditoria` | Lista com filtros |
| `/t/[slug]/configuracoes/dados` | Exportar e excluir empresa |
| `/t/[slug]/clientes/[id]` | Ganha Anonimizar |
| `/conta` | Ganha trocar e-mail, baixar meus dados e excluir conta |
| `/conta/email/[token]` | Confirmar o e-mail novo |
| `/admin`, `/admin/entrar`, `/admin/empresas/[id]`, `/admin/registros` | Administração do Moxeva |

- Perto do limite (80%), o uso é avisado na página do plano e onde se cria. Nada de janela que interrompe.
- A administração tem cabeçalho próprio, para ninguém confundir com a empresa, e não aparece no menu de quem não a tem.
- Ação sem volta diz o que acontece, o que fica e pede confirmação digitada.
- Tudo funciona sem JavaScript, a partir de 375 px, só com teclado e nos dois temas (WCAG 2.2 AA).

## 10. Segurança

### 10.1 Ameaças e controles

| Ameaça | Controle |
|---|---|
| Usuário comum chega à administração | Acesso só por comando; 404; rotas, sessão e conexão ao banco separadas |
| Sessão de administrador roubada | Senha de novo, 30 min e 8 h, cookie próprio que só a administração aceita. **MFA antes da internet** |
| Falha na administração expõe negócios das empresas | O banco não dá essas colunas ao `app_admin` |
| Administrador age sem rastro | Auditoria na mesma transação: se ela falha, a ação não acontece |
| Limite burlado chamando a API direto, ou com pedidos juntos | Conferido na API, com trava na linha da assinatura |
| Empresa excluída por engano, ou por uma sessão roubada | Nome e senha, 30 dias, e-mail a todos os Donos, cancelamento por qualquer um deles |
| Exclusão atinge outra empresa | Contexto de uma empresa por vez, conferência do prazo no banco e uma transação só |
| Conta tomada pela troca de e-mail | Senha, link no endereço novo com a mesma conta conectada, aviso ao antigo |
| Descobrir quem tem conta pela troca de e-mail | Mesma resposta sempre |
| Fórmula escondida num CSV | Textos neutralizados |
| Exportação usada para levar dados | Só Dono e Administrador, com limite e auditoria |

### 10.2 Limites de tentativas

| Ação | Limite proposto |
|---|---|
| Senha para administração, excluir conta ou empresa, trocar e-mail, por pessoa | 5 em 15 min |
| Troca de e-mail, por pessoa | 3 em 1 h |
| Exportações, por pessoa | 10 em 1 h |

### 10.3 Auditoria

Novas ações: `subscription.changed`, `subscription.change_scheduled`, `subscription.change_canceled`; `tenant.closing_requested`, `tenant.closing_canceled`, `tenant.deleted`; `tenant.exported`; `customer.anonymized`; `auth.email_changed`, `auth.account_exported`, `auth.account_deleted`; `platform.admin_granted`, `platform.admin_revoked`, `platform.login`, `platform.tenant_viewed`, `platform.plan_changed`, `platform.tenant_suspended`, `platform.tenant_reactivated`. Nenhuma guarda e-mail, nome de cliente ou senha.

### 10.4 Riscos aceitos

| Risco | Por quê |
|---|---|
| Qualquer Dono sobe de plano de graça | Não há cobrança. O limite é técnico, e não comercial, até a cobrança real |
| Quem tem 5 empresas no Grátis soma 5 vezes o limite | Cada uma tem dados separados; juntar seria pior para quem usa |
| Arquivar e desarquivar clientes para caber no limite | É trabalhoso, e nada se perde |
| Quem copia o banco vê nome e e-mail das pessoas | Já é assim hoje; o banco não fica exposto |
| Administração sem MFA em desenvolvimento | Não está na internet. A condição para produção está na seção 4 |

## 11. Requisitos não funcionais

- Conferir um limite: até 10 ms no banco, com 10 mil clientes e 20 mil orçamentos.
- Página da auditoria: até 50 ms no banco, com 500 mil registros da empresa, com e sem filtros.
- Lista da administração: até 100 ms no banco, com mil empresas.
- Excluir uma empresa com 10 mil clientes e 20 mil orçamentos: medir, sem atrapalhar as outras. Se passar de 60 s, paro e apresento uma alternativa.
- Exportar sem carregar tudo na memória da API.

São metas, ainda não medidas.

## 12. Entrega em seis blocos

Cada bloco tem API, telas, testes, documentação de segurança e revisão, e pode ir ao ar sozinho.

### Bloco 1 — Auditoria consultável
Primeiro porque os blocos seguintes gravam ações novas, e porque o histórico do orçamento precisa sair da auditoria antes de ela ter prazo.

**Pronto quando**
- [x] Toda ação que a API grava tem uma frase em português, e um teste falha se surgir uma sem frase (`shared/audit/action.rs`, `tests/api/audit.rs`, `lib/features/audit/audit.ts`, `audit.spec.ts`)
- [x] Vendas e Leitura recebem 403; outra empresa, 404 (`tests/api/audit.rs`, `access.rs`, `tests/accounts/audit.e2e.ts`)
- [x] IP e navegador não aparecem em nenhuma resposta (`tests/api/audit.rs`)
- [x] O histórico dos orçamentos existentes é idêntico antes e depois da mudança, e não depende mais da auditoria. Provado nos bancos de teste (`tests/api/budget_events.rs`) e no banco de desenvolvimento, com uma cópia de segurança antes (14 eventos em 7 orçamentos, a mesma impressão digital)

### Bloco 2 — Planos, assinatura simulada e limites
**Pronto quando**
- [x] Cada limite é recusado pela API, chamada direto, no valor exato: o último cabe, o seguinte não (`tests/api/plan_limits.rs`)
- [x] Dois pedidos ao mesmo tempo para a última vaga: um só passa, nos três limites (`tests/api/plan_limits.rs`)
- [x] Versão nova não gasta proposta, e a virada do mês segue o horário de São Paulo (`tests/api/plan_limits.rs`, `subscription.rs`)
- [x] Descer de plano não apaga nem esconde nada, e só vale no dia 1º (`tests/api/subscription.rs`, `plan_limits.rs`, `tests/accounts/plan.e2e.ts`)
- [x] As empresas existentes ficam no Grátis, e a conta de demonstração continua funcionando. Provado nos bancos de teste (`tests/api/subscriptions_schema.rs`, `seed_demo.rs`) e no banco de desenvolvimento, com uma cópia de segurança antes
- [x] Toda tela com preço diz que nada é cobrado (`lib/features/billing/plan.spec.ts`)

### Bloco 3 — Administração do Moxeva
**Pronto quando**
- [x] Nenhuma rota concede o acesso; só o comando (`tests/api/platform_access.rs`, `platform_command.rs`; no banco, `platform_schema.rs`)
- [x] Todas as rotas `/v1/admin` dão 404 a quem não é administrador, e o proxy do navegador não chega a elas (`tests/api/platform_access.rs`, `lib/server/api/proxy.spec.ts`, `tests/accounts/platform.e2e.ts`)
- [x] A sessão comum não abre a administração, e a administrativa vence em 30 min e 8 h (`tests/api/platform_access.rs`)
- [x] Direto no banco, `app_admin` não lê cliente, valor, proposta nem senha, e um teste percorre todas as tabelas (`tests/api/platform_schema.rs`)
- [x] Com a auditoria quebrada, nenhuma ação da administração acontece (`tests/api/platform_tenants.rs`, `platform_access.rs`, `platform_command.rs`, `suspension.rs`)
- [x] Empresa suspensa não muda nada por rota nenhuma, e os links dela param (`tests/api/suspension.rs`, `platform_schema.rs`, `tests/accounts/platform.e2e.ts`)

### Bloco 4 — Prazos de guarda e exclusão de empresa
**Pronto quando**
- [ ] Empresa com proposta enviada e aprovada é excluída por inteiro, e a outra fica intacta, linha por linha
- [ ] Antes do prazo, cancelada na última hora ou suspensa: nada é apagado, nem direto no banco
- [ ] Uma falha no meio deixa a empresa inteira como estava
- [ ] Cancelar devolve o acesso e os links
- [ ] Auditoria de menos de 1 ano não sai por nenhum caminho; a mais antiga e os convites de 90 dias somem sozinhos
- [ ] A proteção de propostas enviadas passa em todos os testes atuais

### Bloco 5 — Exportar e anonimizar
**Pronto quando**
- [ ] Os arquivos trazem só dados da empresa certa e abrem com acentos numa planilha; uma fórmula digitada aparece como texto
- [ ] Depois de anonimizar, nome, documento e contatos não aparecem em nenhuma tabela da empresa, fora as propostas aprovadas e os textos livres avisados
- [ ] A proposta aprovada continua igual, e o link dela não abre nem pode ser copiado
- [ ] Nenhum total de orçamento, proposta ou painel muda

### Bloco 6 — Conta: trocar e-mail e excluir
**Pronto quando**
- [ ] Único Dono não consegue excluir a conta, nem com dois Donos tentando ao mesmo tempo
- [ ] Orçamentos e propostas da pessoa ficam, com "Alguém que saiu"
- [ ] O e-mail só muda com o link e a mesma conta conectada; as outras sessões caem e o antigo é avisado
- [ ] A resposta é igual para e-mail livre e ocupado

O critério de saída da etapa, no relatório da Etapa 1 ("limites aplicados no backend com testes; admin isolado e auditado"), se cumpre nos blocos 2 e 3.

## 13. Testes

- Os mesmos moldes: banco `app_test`, API como `app_user`, ponta a ponta com API e banco reais.
- O teste que percorre todas as rotas (`access.rs`) aprende o acesso `platform`. O que procura tabelas sem RLS (`identity_schema.rs`) passa a olhar também os privilégios do `app_admin`; hoje só olha os do `app_user`.
- Os testes de isolamento entre empresas crescem com as tabelas novas e com o contexto de limpeza.
- Prazos são testados mudando datas no banco, como hoje, e não esperando.
- Cada proteção nova é quebrada de propósito uma vez, para confirmar que um teste percebe.

## 14. Dependências novas

Nenhuma biblioteca. A configuração ganha `ADMIN_DATABASE_URL`, opcional.

## 15. O que fica para a Etapa 7

Envio real de e-mail (sem ele, avisos e troca de e-mail só funcionam em desenvolvimento), hospedagem, cópias de segurança e seus prazos, e MFA para a administração. **A administração não deve ser ligada na internet sem MFA:** hoje a API se recusa a iniciar com `ADMIN_DATABASE_URL` em produção, e essa recusa só sai quando o segundo fator existir ([ADR-0020](../decisions/0020-administracao-com-acesso-minimo.md)).

## 16. Documentos a atualizar

ADR-0020 e o índice; modelo de dados (convites, contexto de limpeza, tabelas); modelo de ameaças 3.5; arquitetura e lista de segurança; e as notas das Etapas 1, 4 e 5 que a seção 4 contradiz.

## 17. Perguntas para um advogado

Não sei responder a estas e não as trato como requisito. Nenhuma impede programar, mas convém resolvê-las **antes de ter clientes reais**.

1. Se o cliente de uma empresa pede exclusão, por quanto tempo ela pode ou deve guardar a proposta aprovada, o nome de quem aceitou, o IP protegido e o navegador? **A resposta vale também para a exclusão da empresa inteira** (5.4 e decisão 6), que apaga até as propostas aprovadas. Precisa estar resolvida antes de haver clientes reais.
2. A guarda de registros de acesso do Marco Civil (Lei 12.965/2014, art. 15) se aplica ao Moxeva? O IP guardado como código, e não legível, atende? Excluir uma conta muda algo?
3. Quem é controlador e quem é operador dos dados: o Moxeva, a empresa que o usa, ou cada um numa parte?
4. O que precisam dizer os termos de uso, a política de privacidade e o contrato com cada empresa?
5. São adequados os 30 dias de espera, 1 ano de auditoria (mesmo após a exclusão) e 90 dias para convites?
6. Uma empresa suspensa pode ter a exclusão adiada? Por quanto tempo?
7. Numa suspensão por pedido judicial, o que o Moxeva pode, ou deve, contar à empresa?

## 18. Decisões tomadas

**As 10 recomendações foram aprovadas em 2026-12-29**. O custo de mudar cada uma continua valendo.

**1. Os planos.** Quais nomes, limites e preços usar?
- *Para quem usa:* define quando a pessoa encontra a barreira. Nada é cobrado, então qualquer um pode subir de graça por enquanto.
- *Aprovado em 2026-12-29:* os três da seção 5.1, tratando os preços como provisórios.
- *Mudar depois:* barato antes de haver clientes. Depois, diminuir um limite incomoda quem já usa.

**2. O que acontece ao passar do limite.** Bloquear tudo, ou só impedir de acrescentar?
- *Para quem usa:* com a recomendação, ninguém perde acesso ao que já tem. Só não cria mais.
- *Aprovado em 2026-12-29:* só impedir de acrescentar. Subir de plano vale na hora; descer, no mês seguinte.
- *Mudar depois:* barato.

**3. Quantas empresas cada pessoa pode ter.** Continuar em 5, ou depender do plano?
- *Para quem usa:* nada muda em relação a hoje.
- *Aprovado em 2026-12-29:* continuar em 5 para todos.
- *Mudar depois:* barato para aumentar; ligar ao plano pede repensar de quem é a assinatura.

**4. O que o administrador do Moxeva vê e faz.** É quem mantém o Moxeva ou alguém do suporte.
- *Para quem usa:* o Moxeva vê o nome da empresa, os Donos e o uso, mas **não** vê clientes, valores nem propostas. O suporte vai depender de a pessoa contar ou mostrar o problema.
- *Aprovado em 2026-12-29:* esse acesso mínimo, com trocar plano, suspender e reativar.
- *Mudar depois:* ampliar é possível, mas exige avisar os clientes. Recuar não desfaz o que já foi visto.

**5. Empresa suspensa.** Trancar tudo, ou deixar ler e baixar os dados?
- *Para quem usa:* a equipe lê e exporta, mas não muda nada, e os links enviados param.
- *Aprovado em 2026-12-29:* deixar ler e baixar.
- *Mudar depois:* barato.

**6. Excluir empresa.** Na hora, ou com espera?
- *Para quem usa:* a empresa e os links fecham na hora, e há 30 dias para se arrepender. Depois, tudo some, até propostas aprovadas.
- *Aprovado em 2026-12-29:* 30 dias.
- *Antes de clientes reais:* a resposta do advogado à pergunta 1 da seção 17 também vale aqui. Se a lei mandar guardar as propostas aprovadas, a exclusão da empresa muda.
- *Mudar depois:* o prazo é barato de mudar. O que já foi apagado não volta.

**7. Excluir conta.** O que fica na empresa quando a pessoa vai embora?
- *Para quem usa:* os orçamentos dela continuam, com "Alguém que saiu" no lugar do nome. O único Dono precisa antes passar a empresa adiante ou encerrá-la.
- *Aprovado em 2026-12-29:* assim, e na hora, sem espera.
- *Mudar depois:* passar a guardar nomes só valeria para quem sair dali em diante.

**8. Apagar os dados de um cliente.** O que fazer com as propostas que ele aprovou?
- *Para quem usa:* o nome some do cadastro e das propostas não aprovadas, mas continua nas aprovadas, que são a prova do combinado.
- *Aprovado em 2026-12-29:* manter as aprovadas até um advogado responder à pergunta 1 da seção 17.
- *Mudar depois:* passar a apagar é médio. Apagar agora e se arrepender não tem volta.

**9. Histórico de quem fez o quê.** Por quanto tempo, e quem vê?
- *Para quem usa:* Dono e Administrador consultam o último ano. Vendas e Leitura não veem. O histórico de cada orçamento e proposta continua completo e visível a todos.
- *Aprovado em 2026-12-29:* 1 ano.
- *Mudar depois:* encurtar é barato. Alongar só vale para o que ainda não foi apagado.

**10. Segundo fator de login para a administração (MFA).** É um código no celular, além da senha.
- *Para quem usa:* nada muda. Protege a conta que alcança todas as empresas.
- *Aprovado em 2026-12-29:* deixar fora desta etapa e **não ligar a administração na internet sem ele**.
- *Mudar depois:* médio, e o custo não cresce por esperar. O risco cresce, se a área for ligada sem isso.
