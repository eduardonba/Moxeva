# ADR-0018 — Contextos de RLS por empresa, pessoa e token

- **Status:** aceita (2026-12-22)
- **Altera:** ADR-0008, no item sobre a função `SECURITY DEFINER`
- **Ampliada em 2026-12-26** (Etapa 5, bloco 3): o contexto do link também escreve, e só na própria proposta

## Contexto
Três leituras acontecem sem empresa ativa: listar as empresas da pessoa, resolver o endereço da URL e abrir um link com token (convite; proposta na Etapa 5). A ADR-0008 previa uma função `SECURITY DEFINER` para o link. Com `FORCE ROW LEVEL SECURITY`, a função rodaria como `app_owner` e também seria barrada pelo RLS. Liberar `app_owner` enfraqueceria a proteção que o `FORCE` dá.

## Decisão
Três contextos, cada um numa variável de transação, sem função privilegiada:

| Contexto | Variável | Libera |
|---|---|---|
| Empresa | `app.tenant_id` | Leitura e escrita das linhas da empresa |
| Pessoa | `app.user_id` | Só leitura dos próprios vínculos e das empresas deles |
| Token | `app.token_hash` | Leitura da linha com aquele hash; numa proposta enviada e no prazo, também marcar a visita e responder |

Eles são exclusivos: abrir um limpa os outros. No Rust, só `TenantTx`, `UserTx` e `TokenTx` abrem contextos.

## Consequências
- Nenhum código roda com privilégio acima do `app_user`.
- As policies de `tenants`, `tenant_memberships` e `tenant_invitations` têm uma regra a mais, só de leitura.
- A exclusividade entre contextos precisa de teste: com dois ativos, as regras se somam.

## Evidência
Prova feita em 2026-12-22 no PostgreSQL 18.7, num banco temporário já apagado, como `app_user`:

- Sem contexto, nenhuma linha aparece.
- O contexto da empresa A não lê, altera, apaga nem insere linhas da B, e não consegue mover uma linha para a B.
- Os contextos de pessoa e de token não alteram nada.
- Com empresa e pessoa ativos ao mesmo tempo, apareceu um vínculo de outra empresa: a exclusividade é mesmo necessária.
- A função `SECURITY DEFINER` com `FORCE` não devolveu nenhuma linha.
- O gatilho da auditoria barrou `DELETE` e `TRUNCATE` até para a role dona da tabela.

A prova não substitui os testes automatizados, que hoje existem para os três contextos: `tenant_isolation.rs` confere o que cada um lê e grava direto no banco, e `tenant_context.rs`, que abrir um limpa os outros.

## Implementação
- `TenantTx` e `UserTx` chegaram no bloco 2 da Etapa 4, e `TokenTx`, no bloco 3, junto com `tenant_invitations`.
- As três variáveis são sempre definidas no mesmo comando: não existe um jeito de abrir um contexto sem limpar os outros.
- Só `TokenTx` leva de um link para dentro da empresa dele, e só depois de achar o convite em aberto e dentro do prazo. A empresa vem da linha do convite, nunca de quem fez o pedido.
- `ProposalLinkTx` é o contexto de quem tem o link de uma proposta. Não passa para dentro da empresa nem entrega a conexão: só sabe marcar a visita e responder. As políticas `proposals_by_link`, `proposals_answer` e `proposal_events_link` e o gatilho `guard_proposal` repetem os mesmos limites no banco, e `proposals_schema.rs` os confere direto nele.
