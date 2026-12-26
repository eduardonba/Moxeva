# Etapa 5, bloco 2: decisões de execução e pendências menores

Decisões tomadas durante a implementação do [plano do bloco 2](etapa-5-bloco-2-plano.md), cada uma com o motivo e o custo se estiver errada. As mudanças em relação à especificação estão no começo do plano, e as decisões de arquitetura, em [docs/decisions/](../decisions/README.md).

## API

- **O limite de 200 itens é conferido no orçamento inteiro**, e não no campo dos itens. A biblioteca de validação para a API quando um campo tem erro próprio e erro num item ao mesmo tempo. Se errado: nenhum.
- **O histórico chama a troca de cliente de `customer`**, que é o nome que a tela traduz. Se errado: nenhum.
- **A busca também acha pelo número exato** (`12`, `#12` ou `nº 12`), e ele vem primeiro. É como as pessoas se referem a um orçamento. Se errado: tira-se uma condição da consulta.
- **A data de validade é conferida pela biblioteca `time`**, que o projeto já usava, com mais um recurso ligado. Se errado: nenhum.
- **Duplicar prende os itens do catálogo antes de pegar o número**, e a trava do orçamento deixa passar a conferência de quem exclui o cliente. Sem isso, duplicar poderia parar a criação de orçamentos da empresa por instantes, ou dar erro interno. Se errado: nenhum.

## Telas

- **O editor guarda o texto que a pessoa digitou, e não números.** Nada some nem é reescrito enquanto ela não sai do campo. Se errado: nenhum.
- **Os textos de erro da API ficam num arquivo só**, usado pelo servidor e pelo editor. Se errado: nenhum.
- **"Cadastrar" e "Tentar de novo" são opções da lista de busca**, porque o teclado chega até elas. Se errado: viram botões abaixo do campo.
- **O cliente novo é criado antes do orçamento.** Se o orçamento falhar, tentar de novo usa o mesmo cliente. Se errado: quem desiste no meio deixa um cliente sem orçamento.
- **O filtro por cliente continua quando a pessoa limpa a busca**, e um cliente que não existe dá "Página não encontrada". Se errado: muda uma condição.
- **Na edição simultânea, salvar de novo substitui o que a outra pessoa salvou**, como nas telas de cliente e catálogo. Antes disso, a tela mostra o que está salvo de diferente. Se errado: seria preciso uma tela de comparação.
- **Sair para a página de entrar, ou mudar a página do histórico, não pergunta nada**, porque nada se perde nesses casos. Se errado: tira-se uma condição.

- **O aviso de conflito volta ao recarregar a página**, até a pessoa salvar ou descartar. A cópia da aba guarda a versão em que a edição começou. Se errado: nenhum.
- **Um envio que ficou sem resposta é lembrado.** Se ele foi gravado, a tela reconhece o próprio trabalho e salva por cima, sem dizer que foi outra pessoa. Se errado: nenhum.
- **Depois de "Sair", nada mais é gravado na aba**, até a pessoa desistir e voltar a digitar. Sem isso, uma gravação atrasada trazia de volta o que tinha sido apagado. Se errado: nenhum.
- **As colunas de cada item seguem o espaço que os itens têm**, e não a largura da tela, porque o menu e o resumo ficam ao lado. Se errado: muda uma classe.
- **A lista filtrada por cliente recebe só o nome e a situação dele**, e não o cadastro inteiro. Se errado: nenhum.

## Testes e processo

- **As cinco tarefas da API foram num commit só, e as três das telas em outro.** Separá-las criaria commits que nunca compilaram. Se errado: commits maiores para revisar.
- **Os testes das telas não foram vistos falhar antes de as telas existirem.** O navegador dos testes não abriu naquela rodada, e isso só foi percebido depois. Se errado: um teste que não percebe defeito teria passado; por isso, as telas também entraram na quebra de propósito.

## Pendências menores

Vieram da revisão independente e não impedem o uso:

1. **Remover um item não tem "Desfazer", e "Descartar" não pergunta antes.** No celular, a lixeira fica ao lado de "Descer", e um toque errado apaga o item com a descrição. É a primeira que vale resolver.
2. **Na busca de cliente, um arquivado não aparece**, e a tela oferece cadastrar outro. O texto já diz "Nenhum cliente ativo encontrado"; falta mostrar que existe um arquivado com aquele nome.
3. **Em "Novo orçamento", com a sessão vencida, a busca só oferece "Tentar de novo"**, sem dizer que é preciso entrar.
4. **Quem clica em "Sair" da conta, cancela na pergunta do navegador e recarrega sem digitar mais nada** perde o que estava por salvar. A cópia da aba é apagada no clique.
