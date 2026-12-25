# Etapa 4, bloco 3: decisões de execução e pendências menores

Decisões tomadas durante a implementação do [plano do bloco 3](etapa-4-bloco-3-plano.md), cada uma com o motivo e o custo se estiver errada. As mudanças em relação à especificação estão no começo do plano, e as decisões de arquitetura, em [docs/decisions/](../decisions/README.md).

## API

- **Quem perde o poder enquanto a ação espera na fila recebe a resposta da situação nova:** 403 se foi rebaixado, 404 se foi removido. Se errado: nenhum; é o que o próximo pedido receberia.
- **Quem já participa e abre um convite antigo lê que o link não funciona mais.** Só acontece se o convite nasceu antes do vínculo, e a função da pessoa não muda. Se errado: a mensagem não explica o motivo, mas a tela leva às empresas da pessoa.
- **O aceite fica em `invitations/acceptance.rs`**, separado do envio. São dois lados com regras diferentes: um age dentro da empresa, e o outro só tem o link. Se errado: um arquivo a mais.
- **A auditoria de mudança de função guarda `{from, to}`** e quantos convites foram cancelados junto. É o formato que as outras mudanças já usam. Se errado: a tela da Etapa 6 lê dois formatos.
- **Convites ganharam dois limites por hora que somam todas as empresas:** 40 por quem convida e 20 por e-mail convidado. Sem eles, cada empresa nova recomeçava a contagem (achado da revisão). Se errado: alguém com várias empresas grandes esperaria até uma hora para convidar a 41ª pessoa.
- **Mudar só um arquivo `.sql` agora recompila a API** (`build.rs`). As migrations vão dentro do programa, e `api migrate` dizia ter aplicado uma nova sem aplicar. Se errado: nenhum.
- **Quatro conexões com o banco ficam sempre prontas**, em vez da única do bloco 1. A página de membros faz dois pedidos ao mesmo tempo, e abrir a segunda conexão na hora passava dos 3 segundos de espera. O prazo continua curto, para a resposta sair rápido quando o banco estiver mesmo ocupado. Se errado: mais três conexões do PostgreSQL ocupadas o tempo todo.

## Telas

- **Criar conta por um convite de quem já tem uma volta ao próprio convite**, que passa a pedir para entrar, em vez de mostrar um erro no formulário. Se errado: um carregamento a mais.
- **No Início, "Convidar pessoas" entrou no lugar de "Ver configurações"**, que já está no menu. Se errado: um clique a mais para quem usava o atalho.
- **As ações das listas mantêm o resto do endereço da página** (`keepQuery`), como `?pagina=3`. Se errado: um parâmetro que não devia sobreviver à ação continuaria no endereço.
- **O formulário de convite não se atualiza com a página**, para uma ação nas listas não apagar o que está sendo digitado. Trocar de empresa começa um novo. Se errado: nada; ele só guarda e-mail e função.
- **Uma recusa rola a tela até o aviso**, em todos os formulários. Se errado: a tela se move quando a pessoa não espera.
- **Os ícones do campo de senha chegam depois da página**, porque pesam mais que o campo. Se errado: o botão de mostrar a senha aparece um instante depois.
- **O botão da lista diz "Sair da empresa"**, e não "Sair", que é como o menu da conta encerra a sessão. Se errado: um rótulo mais comprido.
- **Botão que envia direto e botão que pede confirmação viraram componentes** (`ActionForm` e `ConfirmForm`), porque três telas repetiam o mesmo. Sem JavaScript, o de confirmação envia sem perguntar. Se errado: mais arquivos pequenos.
- **Um formulário só avisa no canto da tela quando foi ele que enviou.** Enviado antes de o JavaScript carregar, a confirmação já veio escrita na página e apareceria duas vezes. Se errado: uma confirmação aparece só na página.
- **O caminho de volta ao convite sai do endereço aberto**, e não de `resolve()`, que no servidor devolve um endereço relativo. O login recusava esse endereço e a pessoa perdia o convite. Se errado: nenhum; o endereço aberto é o próprio convite.

## Testes e processo

- **A revisão independente foi feita por dois revisores ao mesmo tempo**, um na API e outro no site, enquanto os testes rodavam. Se errado: as correções que vieram dela não tiveram um segundo leitor, só testes.
- **Os testes de pedidos simultâneos seguram uma trava de propósito**, em vez de repetir 10 vezes e contar com a sorte. Se errado: se a API deixar de usar a trava, o teste leva 60 segundos para falhar.
- **A conta de demonstração recebe o e-mail como parâmetro no código**, porque o banco de testes é um só. O comando usa sempre `demo@moxeva.example`. Se errado: nenhum.
- **`membro_de_outra_empresa_nao_existe` passava antes de a rota existir**, porque toda rota desconhecida também responde 404. Ganhou um pedido igual que precisa dar certo. Se errado: nenhum.
- **Os testes de componentes rodam um arquivo por vez** (`vite.config.ts`). Juntos, eles disputavam um só navegador: um clique levava até 28 segundos, e a suíte falhava por tempo. Se errado: numa máquina rápida, ela demora mais do que precisaria.
- **Os commits seguem a ordem das tarefas, mas várias foram compiladas e testadas juntas**, porque cada compilação leva cerca de 10 minutos neste disco. Se errado: um commit do meio pode ter uma falha que só o seguinte corrige.
- **A regra de que nada muda sem auditoria é testada com uma tabela falsa**, num schema que só aquelas conexões enxergam (`sem_auditoria`, no banco de testes). Se errado: nenhum efeito fora dos testes.

## Pendências menores

Nenhuma impede o uso. Estão na ordem em que eu resolveria.

1. **Cancelar e Esc continuam ativos enquanto o diálogo envia.** A pessoa pode achar que desistiu, e a ação acontece.
2. **Se a internet cai durante uma ação de lista**, a página inteira vira uma tela de erro. No formulário de convite, a mesma queda mostra só uma mensagem.
3. **Abrir convites demais em pouco tempo** (30 em 15 minutos no mesmo endereço IP) mostra "serviço indisponível", em vez de pedir para esperar.
4. **Com dois "Gerenciar" abertos**, os botões "Mudar função" têm o mesmo nome para quem usa leitor de tela.
5. **O registro de um convite refeito não aponta para o anterior** nem guarda a função antiga.
6. **Quem é rebaixado enquanto a ação espera na fila** recebe a recusa, mas ela não vai para a auditoria.
7. **Um convite que vence nos segundos em que o aceite espera** ainda é aceito.
8. **Um clique duplo sem JavaScript ao aceitar** pode levar à tela de entrar, em vez de dizer que o link já foi usado. O vínculo é um só.
9. **Nomes aceitam um endereço de site sem `www`**, e o nome de quem convida vai no e-mail. Vale rever antes de ligar o envio real.
10. **Se a conta de demonstração falhar no meio**, ela fica criada sem mostrar a senha. Só em desenvolvimento; "Esqueci minha senha" resolve.
11. **Na paginação, o botão que não leva a lugar nenhum** não se anuncia como desabilitado.
