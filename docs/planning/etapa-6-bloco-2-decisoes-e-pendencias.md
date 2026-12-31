# Etapa 6, bloco 2: decisões de execução e pendências menores

Decisões tomadas durante a implementação do [plano do bloco 2](etapa-6-bloco-2-plano.md), cada uma com o motivo e o custo se estiver errada. As confirmadas antes estão no [fim do plano](etapa-6-bloco-2-plano.md#escolhas), e as medições, nos [resultados](../security/security-test-results.md).

## O que foi feito

- **Página "Plano"**, no menu de todos: quanto a empresa já usou, os três planos e, só para o Dono, os botões de troca. Diz sempre que é uma demonstração e que nada será cobrado.
- **Limites de pessoas, clientes ativos e propostas por mês.** Quem chega ao limite lê quanto usou e o que pode fazer, e não perde o que digitou. Perto do limite, a tela avisa antes.
- **Subir vale na hora. Descer vale no dia 1º**, e até lá dá para desistir. Nada é apagado nem escondido.
- **Toda empresa começa no Grátis**, inclusive as que já existem.

## Conferência manual

Feita em 2026-12-31, no computador de desenvolvimento (Windows), com o site compilado e a API desta versão.

- **Cópia de segurança** antes, restaurada num banco de teste: a contagem e a impressão digital de cada tabela bateram com as do original. Nesse banco de teste, a migration e o `.down.sql` também foram ensaiados, e a volta deixou tudo idêntico.
- **Banco atualizado** (Tarefa 6, passo 1 do plano): só mudaram as duas tabelas novas, a permissão nova e o registro das migrations. As outras tabelas ficaram com a mesma impressão digital.
- **Uso:** as 2 empresas começaram no Grátis, e nenhuma passa de um limite.
- **Troca de plano pelo site**, numa cópia do banco, já apagada: subir, marcar a descida, desistir e as três frases na auditoria. No banco de desenvolvimento, a página foi só aberta.
- **Entrou na `main`** no mesmo dia (PR 9, `6de5a49`).

## O que não foi verificado

- **Os testes automáticos no Windows.** Rodaram só em Linux.
- **Um leitor de tela de verdade.** A acessibilidade foi conferida por programa e pelo teclado.

## O que a revisão independente achou

Nenhum defeito importante. Estes pontos menores foram corrigidos:

1. **"Continuar no Equipe", apertado logo depois da virada do mês, dava a entender que tinha funcionado**, com a empresa já no Grátis. Agora a mensagem diz em que plano a empresa está.
2. **A pergunta de descer não avisava que um convite já enviado pode ficar sem vaga.** Agora avisa.
3. **O registro de erros podia esconder a causa** de uma falha do banco ao cadastrar um cliente. Sem teste próprio: só muda o que vai para o registro.
4. **Dois testes conferiam menos do que pareciam**, um das permissões do banco e um do que continua funcionando acima do limite. O código já estava certo nos dois.
5. **Uma vírgula** na descrição de um erro do contrato.

Dois pontos ficaram como risco aceito, no [modelo de ameaças](../security/threat-model.md): muitos cadastros de uma vez numa empresa atrasam as outras por cerca de um segundo, e um Dono rebaixado no exato instante da troca ainda consegue trocar.

## Decisões

- **O contrato ganhou `largest`**, que diz se a empresa já está no maior plano. Sem ele, a tela sugeriria mudar de plano a quem não tem para onde ir. Se errado: um campo do contrato.
- **A página não tem trilha de navegação,** porque é um item do menu e nem todos abrem Configurações. Se errado: um componente.
- **A pergunta de descer não fala das propostas,** porque a contagem recomeça no mesmo dia em que a descida vale. Se errado: um texto.
- **O teto de 10.000 clientes fala antes do limite do plano.** Contra ele, trocar de plano não ajuda. Se errado: a ordem de duas linhas.
