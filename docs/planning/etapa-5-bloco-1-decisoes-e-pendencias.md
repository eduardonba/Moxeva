# Etapa 5, bloco 1: decisões de execução e pendências menores

Decisões tomadas durante a implementação do [plano do bloco 1](etapa-5-bloco-1-plano.md), cada uma com o motivo e o custo se estiver errada. As mudanças em relação à especificação estão no começo do plano, e as decisões de arquitetura, em [docs/decisions/](../decisions/README.md).

## API

- **A busca só ignora a pontuação quando o texto parece um documento ou telefone.** Assim `529.982` acha um CPF, mas `50%` não acha todo CNPJ com 50. No catálogo, a pontuação sempre conta, porque `1/4` e `14` são medidas diferentes. Se errado: buscar `50%-1` num cliente exige a pontuação igual.
- **O nome do cliente recusa caracteres invisíveis, mas aceita um endereço de site.** O nome de um cliente ainda não vai em nenhum e-mail. Se errado: rever quando a proposta for enviada por e-mail.
- **Quem salva uma edição manda `{ "revision": n, "customer": {…} }`**, e não os campos soltos. A biblioteca não permite juntar os dois e ainda recusar campos desconhecidos. Se errado: só o formato do contrato.
- **A auditoria de um contato aponta para o cliente** e traz o identificador do contato. O histórico do cliente conta tudo num lugar só. Se errado: nenhum dado pessoal a mais.
- **`rust_decimal` entra só com o recurso que o SQLx já usava.** Com os padrões, o Cargo recompilaria o SQLx inteiro. Se errado: nenhum.
- **Excluir não confere a versão do cadastro.** Quem confirma a exclusão quer apagar o que estiver lá, e a tela já pergunta antes. Se errado: some uma mudança que outra pessoa acabou de fazer.
- **Repetir a mesma edição recebe o aviso de edição simultânea**, porque a primeira já subiu a versão. A tela mostra o que está salvo, que é igual ao que foi enviado. Se errado: um aviso a mais quando a internet falha no meio.
- **Os limites de 10.000 clientes e 5.000 itens podem passar por poucas unidades** com cadastros no mesmo instante. Prender a empresa a cada cadastro deixaria todos em fila. Se errado: nenhum efeito visível.
- **Um telefone sem `+55` não é achado por quem busca com `+55`.** O número fica como foi digitado. Se errado: a pessoa busca de novo só com os números.
- **Códigos do catálogo são comparados sem diferenciar maiúsculas pelas regras do banco**, que dependem do idioma dele. Para letras sem acento, é igual em todos. Se errado: dois códigos com letras acentuadas poderiam ser aceitos como diferentes.

## Telas

- **Um componente só, `RecordAlert`, mostra a edição simultânea e o cadastro repetido.** Toda tela que mostra um mostra o outro. Se errado: nenhum.
- **O campo de dinheiro aceita `1234.56`**, que a Etapa 3 recusava. Sem JavaScript, o servidor recebe tanto o que a pessoa digitou quanto o formato da API, e não tem como distinguir. Se errado: quem digita `12.34` querendo `1.234` vê `12,34` ao sair do campo.
- **O menu ganhou cada entrada junto com a tela dela.** Se errado: nenhum.
- **Um identificador malformado no endereço dá "Página não encontrada" sem chegar à API**, como já era com o endereço da empresa. Se errado: nenhum.
- **Excluir sem JavaScript pergunta na própria página.** Num celular lento, o botão aparece antes de a janela funcionar, e um toque apagaria o cliente com todos os contatos. Remover um contato continua direto, porque são quatro campos. Se errado: um passo a mais para quem está sem JavaScript.
- **O aviso de edição simultânea mostra tudo o que está salvo de diferente da tela**, inclusive o que a própria pessoa mudou, e salvar de novo substitui tudo. É o que o plano previa, e o texto diz isso. Se errado: quem salva sem ler apaga a mudança do colega. A melhoria seria juntar as duas edições campo a campo.
- **Os campos opcionais ignoram o que não se vê**, como marcas que vêm em texto colado, com a mesma lista da API. No nome, a API recusa e explica. Se errado: as duas listas precisam mudar juntas.
- **O rótulo de campo virou um `<label>` comum**, sem a biblioteca bits-ui. A página do convite tinha passado de 100 KB de JavaScript, e a biblioteca só acrescentava ali o que o estilo já faz. Se errado: voltar ao componente dela, com 3,5 KB a mais em cada página pública.
- **As regras dos campos de cadastro ficam num arquivo separado das regras das páginas públicas**, pelo mesmo motivo. Se errado: nenhum.

## Testes e processo

- **O navegador dos testes faz um clique antes de começar.** Neste disco, o primeiro clique de cada rodada leva até 45 segundos e derrubava o teste que viesse primeiro, qualquer que fosse. Se errado: um defeito que só aparece no primeiro clique da página passaria, mas os cenários de ponta a ponta o pegariam.
- **Os testes das cinco tarefas da API foram escritos e vistos falhar juntos**, para compilar menos vezes. Se errado: uma falha seria mais difícil de localizar.
- **As regras do próprio banco passaram na primeira vez**, porque a migration já estava na pasta quando a suíte compilou. Elas tinham sido ensaiadas antes, e depois foram quebradas de propósito. Se errado: um teste que não percebe a falha apareceria nessa quebra.
- **Clientes, edição e contatos foram num commit só.** Separá-los criaria commits que nunca compilaram. Se errado: um commit maior para revisar.
- **A revisão independente foi feita por dois revisores**, um na API, enquanto as telas eram escritas, e outro no site. Se errado: as correções que vieram dela não tiveram um segundo leitor, só testes.

## Pendências menores

Nenhuma impede o uso. A primeira é a que eu resolveria antes.

1. **Abrir o cadastro repetido sai da tela, e o que foi digitado se perde.** O link do aviso abre na mesma aba. Pode abrir em outra e dizer isso no texto.
2. **Excluir volta sempre à primeira página dos ativos**, mesmo para quem estava na página 7 de uma busca ou limpando os arquivados. A lista precisaria passar a busca e a página adiante.
3. **O que se digita durante o "Salvar" do catálogo se perde**, porque a resposta substitui o formulário inteiro e a pessoa continua na mesma tela.
4. **Com um nome comprido no celular, a trilha encolhe também "Clientes" e "Editar".** Só o nome deveria encolher.
5. **O contrato da API descreve o cliente com contatos de um jeito que um validador rigoroso recusaria** (`allOf` com `additionalProperties: false`). O site não é afetado, porque só usa os tipos gerados.
6. **O endereço gravado é lido com as mesmas regras de quem digita.** Se uma regra do endereço ficar mais rígida, um cliente antigo poderia deixar de abrir. Quem mudar a regra precisa separar as duas leituras.
7. **As respostas 400, 413, 415 e 503 não aparecem no contrato da API**, como já era na Etapa 4.
8. **Dois clientes trocando de documento entre si no mesmo instante** podem fazer um dos dois pedidos falhar e precisar ser repetido.
