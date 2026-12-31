# ADR-0020 — Administração do Moxeva com acesso mínimo, e exclusão de dados

- **Status:** proposta (2026-12-31). Aguarda a aprovação do [plano do bloco 3 da Etapa 6](../planning/etapa-6-bloco-3-plano.md)
- **Muda em parte:** ADR-0008 (o `app_admin` deixa de ser só leitura), ADR-0009 (a sessão administrativa é à parte) e ADR-0018 (a administração não abre nenhum dos contextos de lá, e um quarto, de limpeza, fica previsto)

## Contexto

Quem administra o Moxeva precisa cuidar das empresas: ver plano e uso, trocar o plano, suspender e reativar. A administração é a única parte do sistema que atravessa todas as empresas, então uma falha nela é a mais cara de todas.

Três decisões anteriores não bastavam. A ADR-0008 dava ao `app_admin` só leitura, sem dizer de quê. A ADR-0009 previa 30 minutos e 8 horas para administradores, mas existe uma sessão só, de 7 e 30 dias. E "orçamentos e propostas nunca são apagados depois de enviados" contradiz o direito de uma empresa sair levando ou apagando os próprios dados.

Ficaram decididos em 2026-12-29 o acesso mínimo, a empresa suspensa que lê e baixa, e a exigência do segundo fator antes da internet ([especificação](../specs/etapa-6-administracao-e-assinaturas.md), decisões 4, 5 e 10).

## Decisão

**Acesso**

- **O banco garante o que a administração não vê.** O `app_admin` recebe privilégio coluna por coluna: conta clientes sem poder ler o nome deles. Um teste percorre todas as tabelas e colunas e falha se surgir uma fora da lista.
- **Escreve só o indispensável:** o plano, a suspensão, a própria sessão e a auditoria, sem mudar nem apagar registros.
- **As regras do `app_admin` exigem `current_user = 'app_admin'`.** A dona das tabelas participa dessa role e herdaria as regras. Sem a condição, passaria a ver todas as empresas.
- **O acesso é dado e tirado só por um comando no servidor,** com a dona das tabelas. Nenhuma rota faz isso, e as duas roles da API não têm esse privilégio.
- **Sessão à parte,** aberta com a senha: 30 minutos sem uso, 8 horas no total. Só vale junto com a sessão comum que a abriu, e some com ela ou com o acesso, por chave estrangeira.
- **Quem não é administrador recebe o 404 de um endereço que não existe.**
- **Sem segundo fator, não funciona em produção.** A API se recusa a iniciar com `ADMIN_DATABASE_URL` e `API_ENV=production`. A Etapa 7 troca essa recusa pelo segundo fator.

**Rastro**

- Toda ação, e toda abertura da página de uma empresa, é registrada na mesma transação. O que a empresa pode saber gera uma segunda linha, na trilha dela, como "Moxeva", sem nome, IP nem navegador.

**Suspensão**

- Fica em `tenant_blocks`, que a empresa lê e não muda. É conferida junto com a permissão, onde uma rota nova não escapa, e por um gatilho nas tabelas, que pega o que não passa por ali.

**Exclusão de dados** (blocos 4 a 6; aqui só o princípio)

- "Proposta enviada não se apaga" vale enquanto a empresa existir. Excluir a empresa inteira, vencidos os 30 dias, tem caminho próprio, garantido pelo banco, por um contexto de limpeza que só enxerga o que já venceu.
- A administração não exclui empresa, conta nem cliente. Nenhuma parte dela recebe esse privilégio.

## Alternativas

- **`BYPASSRLS` ou leitura de todas as linhas, com a API escolhendo o que mostrar:** mais simples, mas uma falha na API mostraria os negócios de todos.
- **Funções `SECURITY DEFINER` para cada consulta:** esconderiam até o nome de quem não é Dono. Em troca, a lógica iria para dentro do banco, fora das consultas conferidas na compilação.
- **Uma marca de administrador na conta comum:** uma sessão roubada, de até 30 dias, abriria tudo.
- **Um site e uma API separados para a administração:** mais isolamento, e um segundo sistema para manter. Continua possível: o módulo já tem rotas, conexão e sessão próprias.
- **Conferir a suspensão só na API:** o convite, o link do cliente e um pedido já em andamento escapariam.

## Consequências

- (+) Uma falha na administração não mostra cliente, valor, proposta nem senha.
- (+) Coluna nova não chega à administração por descuido.
- (−) Cada informação nova na administração pede uma migration.
- (−) O suporte não vê o que a pessoa vê. Ela precisa contar ou mostrar.
- (−) O `app_admin` alcança nome e e-mail de **qualquer** conta, porque `users` não tem RLS. A API só devolve os dos Donos. Risco aceito.
- (−) O acesso depende de quem tem o servidor, e o registro do comando não sabe quem o digitou.
- (−) Toda tabela nova de empresa precisa do gatilho. Um teste falha sem ele.
