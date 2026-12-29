# Etapa 5, bloco 3: decisões de execução e pendências menores

Decisões tomadas durante a implementação do [plano do bloco 3](etapa-5-bloco-3-plano.md), cada uma com o motivo e o custo se estiver errada. As lacunas da especificação e a escolha feita em cada uma estão no fim do plano, e as decisões de arquitetura, em [docs/decisions/](../decisions/README.md).

## Confirmadas

Vieram do plano, já funcionam assim e foram confirmadas em 2026-12-29. Da mais cara para a mais barata de mudar:

1. **Proposta vencida não pode ser marcada como aprovada.** Se o cliente disser "sim" um dia depois do prazo, é preciso criar outra versão e registrar nela. Para mudar: a regra do banco, a API, a tela e a conta do painel, no bloco 4.
2. **Quando a empresa registra a resposta, o cliente lê "Ateliê Lume registrou esta proposta como aprovada"**, sem o nome da pessoa. O motivo de uma recusa só aparece para a equipe. Para mudar: a resposta pública e um texto.
3. **O link pode ser trocado mesmo depois da resposta.** O antigo para de funcionar, também para o cliente que queira rever o que aprovou. Para mudar: uma condição na API e um botão.
4. **A validade começa em branco quando o orçamento não tem uma.** Para mudar: um valor inicial, como 15 dias.
5. **Um orçamento que só tem um rascunho de proposta não se exclui de uma vez.** Primeiro o rascunho, depois o orçamento. Para mudar: uma regra da exclusão.
6. **Propostas de orçamentos arquivados continuam na lista**, com a marca "Arquivado". Para mudar: um filtro.

## API

- **A resposta pelo link devolve a proposta como ela terminou**, e não só "deu certo". Sem isso, uma resposta aceita poderia voltar como "não encontrada" se o link fosse trocado logo depois. Se errado: nenhum.
- **A conferência de quem é da empresa usa uma conexão com o banco de cada vez.** Com duas, muitas visitas juntas poderiam travar umas às outras. Se errado: uma consulta a mais quando há sessão.
- **Gravar os dados da empresa prende a linha dela antes de comparar**, para o histórico não dizer campos errados com duas gravações juntas. Se errado: nenhum.
- **O histórico de um envio só diz "substituída" para uma proposta ainda no prazo.** A que já tinha vencido não foi substituída. Se errado: uma linha.
- **A auditoria de trocar o link e de cancelar guarda o número e a versão.** O plano não dizia. Se errado: nenhum.
- **O total de um rascunho é o do orçamento agora.** Se errado: um campo passa a vir vazio.
- **O filtro por situação dos orçamentos escolhe uma proposta por orçamento e lê o dia uma vez só**, sem índice próprio, que não ajudou na medição. Se errado: uma consulta.
- **`ProposalState` e `Decision` nasceram na Tarefa 1**, que não compila sem eles. Se errado: nenhum.

## Telas

- **A lista de propostas entrou junto com o item do menu**, para ele nunca apontar para uma página que não existe. Se errado: nenhum.
- **"Situação" é a da proposta, e "Ativos/Arquivados" passou a se chamar "Mostrar".** Se errado: um rótulo.
- **Em Configurações, "Endereço" virou "Endereço no site"**, porque agora há também o endereço da empresa. Se errado: um rótulo.
- **"Sem proposta" e "Aguardando resposta"** são os nomes dos dois filtros que o plano não nomeava. Se errado: dois textos.
- **Dentro de uma frase, a hora sai sem vírgula** ("25/12/2026 14:30"). Se errado: uma função.
- **Se outra versão foi aprovada durante o envio, a tela diz "A versão 1 acabou de ser aprovada"**, e não "O cliente acabou de aprovar": quem marcou pode ter sido a empresa. Se errado: um texto.
- **Registrar a resposta são dois botões**, com a observação em cima, em vez de escolher e enviar. Se errado: um formulário.
- **"Gerar link" fica desativado, com o motivo, quando já há uma versão aprovada ou o orçamento está arquivado.** Se errado: nenhum.
- **"Criar nova versão" existe também na página da proposta**, para a recusa aparecer ali mesmo. Se errado: uma ação a menos.
- **"Ver o conteúdo aprovado" descarta o que foi digitado**, mas só depois de carregar o aprovado. Se errado: um botão.
- **Se a resposta do cliente ficar sem retorno, a página diz que não sabe se ela chegou e mantém o que foi digitado.** Tocar de novo é seguro: ela só vale uma vez. Se errado: um texto.
- **A página de erro do cliente tem o título "A proposta não abriu"** quando o problema é passageiro. Se errado: um texto.
- **"Aprovar" e "Recusar" ficam presos embaixo também no computador**, e tocar neles leva até o formulário. Numa proposta longa, parecia que nada acontecia. Se errado: uma classe e uma linha.

## Testes e processo

- **As tarefas foram feitas uma de cada vez**, e não as seis da API juntas, como no plano, que contava com compilações mais lentas. Se errado: nenhum.
- **Testes que dependem do envio ficaram na Tarefa 4**, onde ele passa a existir. Se errado: nenhum.
- **Trocar o link de uma cancelada é barrado pela tabela, e não pelo gatilho.** O teste espera esse código. Se errado: nenhum.
- **Os componentes da página da proposta são testados pela página**, e não um a um. Se errado: quatro arquivos de teste a mais.
- **O teste de quem viu a proposta roda no navegador**, porque depende de a página estar visível. Se errado: nenhum.
- **A proposta vencida do teste de ponta a ponta é montada com o `psql`**, procurado também na pasta do instalador do Windows, porque o projeto não tem biblioteca de banco no site. Se errado: um arquivo de teste.
- **Com 40 mil propostas numa empresa, algumas listas passam da meta de 50 ms.** A última página leva cerca de 90 ms, e a contagem com busca, até 78 ms; as outras passam por pouco ([medições](../security/security-test-results.md)). Escolher os códigos antes de buscar o resto baixaria a última página para 50 ms. Não foi feito porque é a página 1.600, e nenhuma empresa pequena chega perto disso. Se errado: uma consulta.

## Pontos que a revisão deixou em aberto

A revisão independente não julgou estes pontos por serem escolha de produto. Ficam como estão:

- **Um vendedor que abre o link numa janela anônima pode aprovar.** Não há como distinguir do cliente. O histórico guarda o nome digitado e o navegador.
- **Uma visita sem JavaScript não conta como visualização.** A empresa vê "Enviada" até o cliente responder.
- **Dados do cliente ou da empresa mudados durante a conferência não barram o envio.** A folha final aparece logo depois. Se errado: mais duas revisões no contrato.
- **Quem tem o link pode gastar o limite de respostas dele**, de 10 em 15 minutos. O limite evita abuso, e passa sozinho.
- **Uma empresa com proposta enviada não pode ser excluída.** Excluir empresas é assunto da Etapa 6.
- **O histórico mostra os 100 eventos mais novos.** Só passaria disso quem trocasse o link dezenas de vezes.
- **O título na lista de orçamentos aprovados é o atual**, que é o que a busca lê. Na página, vale o aprovado.
- **Desfazer a migration apaga as propostas**, como se espera de um `down`.

## Pendências menores

As cinco que a revisão independente deixou foram resolvidas depois, cada uma com um teste que falhava antes:

1. **Aprovação que chega durante o salvamento do orçamento.** O botão Salvar ficava parado, ou a tela dizia "Orçamento salvo". Agora ela diz que o orçamento foi aprovado e mantém o que foi digitado.
2. **O que ficou por salvar numa aba**, quando a página é aberta de novo depois da aprovação. Agora há um aviso com "Descartar". O aviso não mostra o que foi digitado, porque nada daquilo pode mais entrar no orçamento.
3. **Resposta sem retorno seguida de link trocado.** O cliente lia que a resposta não tinha sido registrada, o que podia ser falso. Agora a página diz que não dá para confirmar e pede para falar com quem enviou.
4. **O rascunho que sobra num orçamento aprovado** mostrava o total do orçamento. Agora não mostra total. No contrato da API, `total` pode vir nulo nas listas de propostas, só nesse caso.
5. **Rascunho por salvar, sem JavaScript.** A pergunta antes de gerar o link agora avisa que o que não foi salvo não vai na proposta.

## Para a Etapa 7

**O proxy de produção não pode gravar o caminho de `/p/` nos logs de acesso.** Ele contém o link da proposta. A API e o servidor do site não gravam; o proxy gravaria. Está também no [checklist de segurança](../security/security-checklist.md).
