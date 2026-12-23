# Etapa 4, bloco 1: decisões de execução e pendências menores

Decisões tomadas durante a implementação do [plano do bloco 1](etapa-4-bloco-1-plano.md), cada uma com o motivo e o custo se estiver errada. As decisões de arquitetura ficam em [docs/decisions/](../decisions/README.md).

## Segurança

- **Custo do Argon2id: 46 MiB e 2 iterações**, em vez de 19 MiB: o login levava cerca de 50 ms, abaixo da meta de 100 a 500 ms. Se errado: mais memória por login (até 184 MiB com 4 ao mesmo tempo); num servidor mais lento, ajustar as constantes de `password.rs`. Os hashes antigos são refeitos no próximo login.
- **Limites de cadastro e de recuperação separados.** O da recuperação é de 3 por hora por e-mail + IP, com aviso, e de 20 por hora por conta, em silêncio. Se errado: alguém pode receber até 20 mensagens de recuperação por hora que não pediu.
- **Contadores de tentativas em memória**, 10.000 por limite; sem espaço, sai o que tem menos tentativas. Se errado: com mais de uma instância da API, cada uma conta separado.
- **Sair da conta não passa pelo limite de chamadas** quando há sessão. Se errado: nenhum; cada sessão só pode ser encerrada uma vez.
- **Cookie recusado não é apagado** pelo site; o próximo login o substitui. Se errado: quem tem uma sessão vencida faz uma chamada a mais à API por página, até entrar de novo.
- **`Referrer-Policy: strict-origin`** nas páginas com token, em vez de `no-referrer`, que quebrava os formulários. Se errado: outros sites ficam sabendo do domínio, nunca do link.
- **O web não inicia com origem `https` sem `ADDRESS_HEADER`.** Se errado: um servidor em https sem proxy precisa de um proxy ou de outra solução para o endereço.
- **O login confere de novo a senha guardada dentro da transação**, para não abrir sessão com uma senha que acabou de mudar. Se errado: uma consulta a mais por login.
- **Tentativa devolvida quando o servidor está ocupado ou o banco falha.** Se errado: erros do servidor não gastam o limite.
- **`Secret` vira `[REDACTED]` também ao serializar**, porque a biblioteca de validação copia o valor recusado para dentro do erro. Se errado: uma senha que precise ser serializada sairia oculta.

## API

- **Corpo grande demais** tem um tipo de erro próprio (`payload-too-large`, 413) e **campo desconhecido** dá 422 sem `errors`. Se errado: mudar o contrato e o texto da tela.
- **A lista de dispositivos mostra até 100 sessões.** Se errado: quem tiver mais não vê as mais antigas; "encerrar as outras" vale para todas.
- **`migrate --create-db`** cria o banco se ele não existir, para os testes de ponta a ponta não dependerem do `psql`. Se errado: um nome digitado errado cria um banco vazio, só com essa opção.
- **Sem conexão livre com o banco, a resposta é "servidor ocupado" (503)**, e não um erro interno (500). Passa sozinho, e a tela já sabe pedir para tentar de novo. Se errado: um pool pequeno demais aparece para a pessoa como ocupado; a causa fica no log como erro.
- **Uma conexão com o banco fica sempre pronta**, e a API insiste na primeira ao iniciar. Antes, a última conexão fechava depois de 10 minutos sem uso, e a visita seguinte recebia "servidor ocupado" enquanto outra abria. Se errado: uma conexão do PostgreSQL fica ocupada o tempo todo. O aviso ainda pode aparecer na primeira visita depois de o banco reiniciar.

## Telas

- **Os erros aparecem ao enviar**, e não ao sair do campo: o texto do erro empurrava o botão e o clique se perdia. Se errado: a pessoa só vê o erro depois de clicar.
- **Confirmações aparecem como aviso no canto**. Se o envio foi feito sem JavaScript, ou antes de ele carregar, aparecem na própria página. Se errado: trocar em `FormAlert.svelte`.
- **`zod/mini` no lugar do Zod completo e sem `tailwind-variants`**, para as páginas públicas caberem em 100 KB. Se errado: a sintaxe dos schemas é um pouco mais longa.
- **Superforms e Zod em `devDependencies`**, porque o build os embute no servidor. Conferido: o servidor compilado não importa nenhum dos dois.

## Testes e processo

- **Um banco e um executável para os testes da API**, em vez de um por teste: criar um banco leva de 16 segundos a 16 minutos num HD mecânico. Se errado: os testes precisam continuar usando dados próprios.
- **Parte dos testes foi escrita junto com o código**, sem ver cada um falhar antes. Para compensar, quebrei as proteções de propósito, uma por vez, e conferi que algum teste falhava. Se errado: algum teste pode não provar nada.
- **Menos commits do que tarefas** (tabelas, API, telas, correções, ponta a ponta), porque as partes foram verificadas juntas. Se errado: histórico menos detalhado.
- **Os testes no navegador fazem um aquecimento** antes de contar o tempo, e os cenários de contas rodam um por vez. Num HD mecânico ocupado, só abrir o navegador já levou mais de 3 minutos. Se errado: a suíte leva cerca de 6 minutos, mais do que precisaria num SSD.
- **CI:** o passo que confere `.sqlx` e o job de contas foram escritos e revisados, mas nunca rodaram, porque ainda não há repositório no GitHub.

## Pendências menores

- [ ] `auth_tokens` sem índice por e-mail ou pessoa. As linhas duram no máximo 24 h, então o efeito é pequeno por enquanto.
- [ ] Entrar com outra sessão ainda aberta no mesmo navegador deixa a antiga na lista de dispositivos até vencer.
- [ ] Sem JavaScript, dois cliques em "Criar conta" podem mostrar "Este link não funciona mais", embora a conta tenha sido criada.
- [ ] Se o JavaScript está ligado mas não carrega, o menu da conta não abre, e é nele que fica o Sair. Com o JavaScript desligado, o botão aparece direto.
- [ ] `ana+1@…` e `ana+2@…` contam como e-mails diferentes no limite de mensagens. O limite por IP continua valendo.
- [ ] Docker: o Compose cria o banco `app` pela variável `POSTGRES_DB`, e o `01-roles.sql` tenta criá-lo de novo. A primeira subida deve falhar. Conferir quando o Docker estiver instalado.
- [ ] Docker: a rede `mail`, por onde a API fala com o provedor de e-mail, e o `/tmp` em memória também não foram testados.
