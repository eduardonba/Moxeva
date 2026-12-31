# Etapa 6, bloco 3: decisões de execução e pendências menores

Decisões tomadas durante a implementação do [plano do bloco 3](etapa-6-bloco-3-plano.md), cada uma com o motivo e o custo se estiver errada. As confirmadas antes estão no [fim do plano](etapa-6-bloco-3-plano.md#escolhas), e as medições, nos [resultados](../security/security-test-results.md).

## O que foi feito

- **Administração do Moxeva, em `/admin`.** A lista das empresas, com busca pelo nome, pelo endereço ou pelo e-mail do Dono; a página de cada uma, com os Donos, o plano e o uso; e os registros de tudo o que se fez ali, inclusive abrir a página de uma empresa.
- **Ela não vê clientes, valores nem propostas.** Quem garante é o banco, que não entrega esses dados a ela, e não só a tela.
- **O acesso só é dado por um comando no servidor.** Para entrar, digita-se a senha de novo, e a área fecha depois de 30 minutos sem uso ou de 8 horas. Quem não tem o acesso vê a página de um endereço que não existe.
- **Trocar o plano de uma empresa**, na hora. O Dono pode trocar de novo depois.
- **Suspender e reativar.** Suspensa, a empresa lê e baixa tudo e não muda nada; os links de propostas param; e uma faixa explica, em todas as páginas. Reativar devolve tudo, inclusive os links e os convites.
- **Quem também participa de outra empresa não é afetado:** continua gravando na outra e pode criar uma nova. Tem teste próprio.

## Conferência manual

Feita em 2026-12-31, no computador de desenvolvimento (Windows), com o site compilado e a API desta versão.

- **Cópia de segurança** antes, restaurada num banco de teste: a contagem e a impressão digital de cada tabela bateram com as do original. Nesse banco, a migration e o `.down.sql` também foram ensaiados, e a volta deixou tudo idêntico.
- **Banco atualizado:** só apareceram as três tabelas novas, vazias, e o registro da migration. As outras tabelas ficaram com a mesma impressão digital.
- **Acesso dado à conta de demonstração,** a única usada neste computador.
- **A empresa de demonstração foi suspensa e reativada** pela administração. Nenhuma empresa ficou suspensa.
- **Entrou na `main`** no mesmo dia (PR 10, `5e3b82b`).

## O que o CI achou

Duas falhas, nenhuma no programa, corrigidas antes de entrar na `main`:

- **Os metadados de uma consulta da auditoria estavam desatualizados.** O SQLx marca os campos opcionais pelo plano que o PostgreSQL escolhe, e a migration muda esse plano num banco vazio, como o do CI. Vale gerar os metadados sempre num banco vazio, só com as migrations.
- **O teste que procura segredos nos logs falhou por acaso:** o número procurado apareceu nas frações de segundo de um horário. Agora os números procurados são mais longos.

## O que não foi verificado

- **Os testes automáticos no Windows.** Rodaram só em Linux.
- **Um leitor de tela de verdade.** A acessibilidade foi conferida por programa e pelo teclado.
- **A recusa em produção, pelo executável.** Ele parou antes, por faltar outra configuração obrigatória. A recusa passou no teste do código que lê a configuração.
- **Os testes não foram vistos falhar antes do código**, como o plano pedia, em quase todas as tarefas do site e em boa parte das da API: foram escritos junto. Para compensar, quebrei 50 proteções de propósito, uma por vez, e todas foram percebidas.

## O que a revisão independente achou

Uma revisão da ramificação inteira, com testes próprios, não achou como chegar à administração sem o acesso, nem como uma empresa suspensa mudar algo. **Um achado importante, corrigido:** a página de `/admin` era igual à de um endereço inventado, mas pedidos menos comuns não, como `/admin/`, com a barra no fim. Por eles, alguém de fora confirmaria que o endereço existe. Nenhum dado saía. Agora o servidor decide se a administração existe para quem pede antes de escolher a página, e 1.176 pedidos comparados saíram iguais.

**Menores, corrigidos:**

- **O texto aprovado para o pedido judicial não estava na tela.** A faixa e a auditoria só deixavam o motivo de fora. Agora dizem "Para saber o motivo, fale com a equipe do Moxeva", e as palavras "pedido judicial" não vão mais no código que a empresa recebe.
- **Mudar o motivo aparecia para a empresa como uma segunda suspensão.** Agora a auditoria dela diz que o motivo mudou.
- **Com a API fora do ar, ou depois de muitos pedidos, `/admin` dava outra resposta.** Agora só vê o erro quem já digitou a senha da administração.
- **O proxy do navegador respondia sem o número do pedido** nos endereços da administração, e com ele nos outros.

**Menor, que ficou:** se a sessão da administração vencer com o formulário de suspensão preenchido, o motivo e o endereço são digitados de novo. São dois campos.

## O que os testes com navegador acharam

1. **Dava para separar `/admin` de um endereço inventado**, comparando o código das duas páginas. Corrigido: são idênticas, fora o que muda a cada pedido.
2. **Suspender pelo teclado fazia o foco se perder.** Corrigido.

## Decisões

- **Mudar o motivo de uma suspensão também pede o endereço da empresa.** O formulário é o mesmo de suspender, e assim uma aba antiga não suspende de novo, sem querer, uma empresa já reativada. Se errado: uma condição na tela.
- **Trocar o plano não pede confirmação.** Vale na hora, não apaga nada e se desfaz do mesmo jeito. Se errado: um diálogo, que já existe pronto.
- **Pedir o plano que a empresa já tem não muda nada**, nem apaga uma troca marcada pelo Dono, nem fica registrado. Se errado: uma condição.
- **Recarregar a página de uma empresa registra outra abertura**, também depois de cada ação. É mais do que o necessário, mas nunca de menos. Se errado: juntar as aberturas seguidas.
- **As telas de cadastro de uma empresa suspensa dizem que ela está suspensa**, e não que falta permissão. Só aparecem a quem digita o endereço delas, porque os botões somem. Se errado: um texto.
- **A lista "Suas empresas" marca a suspensa.** O contrato ganhou um campo para isso. Se errado: um campo.
- **Um teste novo impede dois nomes iguais no contrato da API.** Um nome repetido fazia o site ler o formato errado sem avisar. Aconteceu durante o bloco e foi corrigido.
- **Cada página de `/admin` confere duas vezes se a pessoa administra**, uma antes de escolher a página e outra ao carregá-la. Custa poucos milésimos de segundo, e só ali. Se errado: tirar a segunda, com menos proteção.
- **O CI não mudou.** Ele já tinha a senha da role `app_admin`, e o script dos testes monta o endereço do banco a partir dela.

## Pendências menores

1. **O pedido judicial pode ser deduzido.** Os outros três motivos aparecem para a empresa, como aprovado. Quem ler "Para saber o motivo, fale com a equipe do Moxeva" e conhecer o sistema pode concluir que é esse. Mostrar a mesma frase também em "outro motivo" evitaria isso, e é uma escolha em aberto.
2. **O endereço `/admin` aparece no JavaScript público do site**, na lista de páginas, e para quem tem conta a resposta demora alguns milésimos de segundo a mais. As respostas são iguais, mas quem ler o código acha o endereço. O que fica escondido é o conteúdo e quem o usa.
3. **O gatilho da suspensão só vigia a role `app_user`.** Uma API configurada, por engano, com a dona das tabelas perderia essa segunda barreira, sem aviso. O `.env.example` e o CI usam a role certa. Vale recusar outra role ao iniciar, como já se faz com a da administração, antes de ir para a internet.
4. **Falta um e-mail de atendimento** no aviso da suspensão, antes de haver clientes na internet (escolha 4 do plano).

## Para a Etapa 7

- **Segundo fator de login para a administração, e só então tirar a recusa de `API_ENV=production`** ([ADR-0020](../decisions/0020-administracao-com-acesso-minimo.md)).
