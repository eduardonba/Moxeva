# Etapa 6, bloco 1: decisões de execução e pendências menores

Decisões tomadas durante a implementação do [plano do bloco 1](etapa-6-bloco-1-plano.md), cada uma com o motivo e o custo se estiver errada. As confirmadas antes estão no [fim do plano](etapa-6-bloco-1-plano.md#escolhas), e as medições, nos [resultados](../security/security-test-results.md).

## O que foi feito

- **Tela de auditoria**, em Configurações, para Dono e Administrador. Cada linha é uma frase, como "Ana mudou telefone do cliente Padaria Sol.", com o dia e a hora. Dá para filtrar por pessoa, assunto e período.
- **O histórico dos orçamentos ganhou um lugar só dele.** Antes, saía da auditoria, que vai ter prazo no bloco 4. Quem usa não vê diferença.

## Conferência manual

Feita em 2026-12-30, no computador de desenvolvimento (Windows), com o site compilado e a API desta versão.

- **Cópia de segurança** antes, restaurada num banco de teste: as contagens de todas as tabelas e a impressão digital do histórico bateram com as do original.
- **Banco atualizado** (Tarefa 5, passo 1 do plano): 14 eventos em 7 orçamentos, com a mesma impressão digital antes e depois.
- **Tela conferida pelo site**, na conta de demonstração: lista, filtro por assunto, "Mais antigas", aviso de datas trocadas e o histórico de um orçamento antigo.
- **Entrou na `main`** no mesmo dia (PR 8).

## O que não foi verificado

- **Os testes automáticos no Windows.** Rodaram só em Linux. Os scripts do Windows não mudaram neste bloco.
- **Um leitor de tela de verdade.** A acessibilidade foi conferida por programa e pelo teclado.

## O que a revisão independente achou

Nenhum defeito importante. Estes pontos menores foram corrigidos:

1. **O erro das datas trocadas não era lido em voz alta** por um leitor de tela. Agora é, e o número de registros também é lido de novo a cada filtro.
2. **Ponto dobrado** em nomes como "Sol Ltda.": a frase terminava em "Ltda..".
3. **Duas respostas de erro diferentes do plano:** o código de "fim antes do começo", com o texto dele, e o campo de um assunto que não existe.
4. **Um ano pela metade, como 0202, era ignorado sem aviso.** Agora o próprio navegador recusa.
5. **"Alguém que saiu saiu da empresa."** virou "Alguém saiu da empresa."
6. **Faltavam dois testes:** excluir uma empresa que tem histórico de orçamento, e desfazer a migration depois de gravar eventos novos. O código já estava certo nos dois.

## Decisões

- **O contrato ganhou `replaced`**, a versão que uma proposta enviada substituiu. O plano não o listava, mas a frase aprovada, "no lugar da versão anterior", precisa dele. Se errado: um campo do contrato.
- **"Alguém que saiu" também aparece no meio da frase**, quando a pessoa removida não tem mais conta: "Ana removeu alguém que saiu." Se errado: um texto.
- **A versão da proposta só aparece a partir da segunda**, como no resto do site. Se errado: um texto.
- **Com as datas trocadas, a lista de pessoas do filtro fica só com a escolhida**, sem o nome, até a data ser corrigida, porque a tela nem consulta a API. Se errado: uma chamada a mais.
- **O botão "Auditoria" fica no alto de Configurações**, e não no menu lateral. Se errado: um link.
- **Uma data que não existe, escrita à mão no endereço, é ignorada.** O plano dizia as duas coisas: ignorar, na tarefa da tela, e avisar, no contrato de erros. A API avisa; a tela ignora. Se errado: uma mensagem no campo.

## Pontos em aberto

- **"Nada aconteceu ainda" numa empresa parada há mais de um ano** não é bem verdade. O texto foi aprovado assim, e a linha de baixo diz que a tela mostra o último ano. Mudar é barato.
- **O filtro lista também quem só agiu há mais de um ano.** Escolher essa pessoa mostra uma lista vazia.
- **Os downloads de PDF ocupam boa parte da lista** na conta de demonstração, visto no uso real em 2026-12-30. Falta decidir se devem aparecer; até lá, nada muda.
