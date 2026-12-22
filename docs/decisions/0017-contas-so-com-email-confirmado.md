# ADR-0017 — Contas só com e-mail confirmado

- **Status:** aceita (2026-12-22)
- **Altera:** ADR-0009, só no item "Rotação"

## Contexto
O plano da Etapa 1 deixava a pessoa entrar antes de confirmar o e-mail. Isso contradiz a regra de não revelar quem tem conta: bastaria cadastrar o e-mail de outra pessoa e tentar entrar. Também abre espaço para o sequestro prévio: alguém cadastra o e-mail da vítima com uma senha própria e espera a vítima clicar no link.

O plano também previa trocar a sessão de quem tem a função alterada por outra pessoa. O token está no cookie do navegador dela, então o servidor não consegue trocá-lo.

## Decisão
- O cadastro pede só o e-mail. Nome e senha são definidos por quem abre o link recebido, e só então a conta é criada.
- Toda conta em `users` tem e-mail confirmado. Não existe estado "não confirmada".
- Token de sessão novo ao entrar, trocar a senha, criar empresa e aceitar convite, porque a resposta vai para o navegador da própria pessoa.
- Mudança de função feita por outra pessoa não mexe na sessão: a API consulta a permissão a cada requisição, e a mudança vale na seguinte.

## Consequências
- Um passo a mais no primeiro acesso.
- Cadastro, login e recuperação têm respostas iguais com ou sem conta.
- Sem e-mail funcionando, ninguém cria conta. Em desenvolvimento, as mensagens são gravadas em arquivo.
