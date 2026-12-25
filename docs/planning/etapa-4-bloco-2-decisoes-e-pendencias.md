# Etapa 4, bloco 2: decisões de execução e pendências menores

Decisões tomadas durante a implementação do [plano do bloco 2](etapa-4-bloco-2-plano.md), cada uma com o motivo e o custo se estiver errada. As mudanças em relação à especificação estão no começo do plano, e as decisões de arquitetura, em [docs/decisions/](../decisions/README.md).

## API

- **O formato do endereço é conferido antes da consulta.** Um `%00` em `/v1/t/%00` faria o PostgreSQL devolver erro, e a API responderia 500 em vez de 404. Se errado: nenhum custo; só evita uma consulta.
- **O identificador da empresa nova nasce no código que abre o contexto dela**, e ninguém de fora o escolhe. Se errado: nenhum; é o que impede "criar" uma empresa que já existe.
- **As operações do contrato se chamam `create_tenant`, `open_tenant` e `rename_tenant`.** O nome da função vira o nome da operação, e um `create` se repetiria nos próximos módulos. Se errado: nenhum.
- **A lista de empresas pede a ordem alfabética do português na própria consulta** (`pt-BR-x-icu`). A ordem padrão depende do servidor, e na imagem do Docker "Ótica" iria para depois de "Zeta". Se errado: um PostgreSQL sem ICU recusaria a consulta. As imagens oficiais costumam vir com ele, mas falta conferir quando o Docker rodar.
- **Recusa por falta de permissão auditada uma vez por minuto** por pessoa, empresa e permissão. Se errado: quem insiste durante horas aparece como até 60 registros por hora, e não um por tentativa.

## Telas

- **O menu da pessoa ganhou "Suas empresas".** Sem ele, de Minha conta só se voltava a uma empresa pela página inicial. Se errado: um item a mais no menu.
- **Os links para outras empresas só carregam no clique.** No resto do site, passar o mouse já carrega a página, e a API guardaria aquela empresa como a última aberta. Se errado: abrir outra empresa leva alguns milissegundos a mais.
- **Cada mudança de página na área logada relê a pessoa e as empresas dela.** Sem isso, uma aba aberta não mostrava a empresa criada ou renomeada em outra. Se errado: um pedido a mais ao servidor em páginas que não faziam nenhum.
- **No celular, o menu da pessoa mostra um ícone no lugar do nome**, para o nome da empresa ter espaço no cabeçalho. Se errado: a pessoa só vê o próprio nome ao abrir o menu.
- **`EmptyState` aceita o nível do título** (`h2` ou `h3`), para uma página não pular do título principal para um subtítulo de terceiro nível. Se errado: nenhum.
- **Nome de pessoa e de empresa usam a mesma regra** no formulário, como na API. Se errado: separar em `schemas/text.ts`.

## Testes e processo

- **O código das Tarefas 2 a 5 foi compilado junto**, com um commit por tarefa, porque cada compilação leva cerca de 25 minutos neste disco. Os testes de cada uma foram vistos falhar antes. Se errado: um commit intermediário pode não compilar sozinho; só o conjunto foi conferido.
- **As migrations dos testes são lidas ao rodar**, e não na compilação, para mudar uma sem recompilar tudo. Se errado: um `.sql` inválido só aparece ao rodar os testes.
- **Um arquivo de teste por assunto** (`tenant_context`, `tenants`, `tenant_create`, `account`), em vez de tudo em `tenants.rs`. Se errado: só organização.
- **O cenário "API fora do ar" ficou em `home.e2e.ts`**, junto do que já existia para `/conta`. Se errado: nenhum.
- **Os metadados do SQLx (`.sqlx`) dos primeiros commits vieram do banco de testes**, que já tinha as tabelas novas. Se errado: nenhum; os dois bancos têm as mesmas migrations.
- **O cenário "passar o mouse" espera 300 ms com o mouse parado.** Sem a espera, ele passava mesmo com a proteção do menu removida. Se errado: a suíte leva menos de um segundo a mais.

## Revisão independente

Nenhum problema crítico, e nenhuma forma encontrada de ler ou gravar dados de outra empresa. Sete pontos foram levantados, e seis estão corrigidos:

| Ponto | O que mudou |
|---|---|
| A aba aberta mantinha a lista antiga de empresas (importante) | A carga da área logada se repete a cada página |
| Salvar depois de perder o acesso dizia "tente de novo" | A mensagem diz que não existe mais ou que não há acesso |
| A última empresa aberta dependia só da regra do banco | A consulta também confere o vínculo (duas barreiras, ADR-0008) |
| Nomes com acento fora de ordem na imagem do Docker | Ordem do português escrita na consulta |
| O exemplo que prova a proteção do `TenantContext` pode deixar de valer sem aviso | Comentário ao lado dos campos |
| Duas abas de configurações com o mesmo título | O título começa com o nome da empresa |

## Pendências menores

O bloco 3 resolveu a 1 (a tela de criar empresa mostra as que a pessoa já tem), a 3 (caracteres invisíveis são recusados) e a 5 (as migrations dos blocos 2 e 3 foram desfeitas e refeitas no banco de testes). A 6 folgou um pouco: a página de entrar tem 95,8 KB.

1. **Resposta perdida ao criar uma empresa.** Se a conexão cair depois de a API gravar, a pessoa volta para a tela de entrar e, ao entrar de novo, vê o formulário vazio, sem saber que a empresa existe. O mesmo pode acontecer com um clique duplo sem JavaScript. Resolver junto com a troca de token do bloco 3: mostrar as empresas existentes nessa tela ou marcar cada envio com um código único.
2. **Mais de 100 empresas por pessoa:** a lista mostra só as 100 primeiras.
3. **Caracteres invisíveis em nomes** de pessoa e de empresa são aceitos. Rever antes de os nomes irem em e-mails de convite (bloco 3).
4. **`ø`, `ß` e `æ` viram hífen no endereço**, em vez de letras parecidas.
5. **O script que desfaz a migration nunca foi executado.** Só foi lido.
6. **A página de entrar está a 3 KB do limite** de 100 KB de JavaScript inicial.
