# Etapa 5, bloco 4: decisões de execução e pendências menores

Decisões tomadas durante a implementação do [plano do bloco 4](etapa-5-bloco-4-plano.md), cada uma com o motivo e o custo se estiver errada. As confirmadas antes estão no fim do plano, e as medições, nos [resultados](../security/security-test-results.md).

## O que foi feito

- **PDF de orçamentos e propostas**, para a equipe e para o cliente que tem o link. Uma proposta aprovada, recusada, cancelada ou vencida diz isso no alto da folha.
- **Logo da empresa**, em Configurações. Aparece no PDF e na página do cliente.
- **Painel da empresa**, com indicadores, gráfico e atividades recentes, em 30 dias, 90 dias ou 12 meses.
- **Conta de demonstração com dados**, para ver tudo funcionando em desenvolvimento.

## Conferência manual

Em 2026-12-30, no Windows, com o site compilado e a conta de demonstração, o envio de uma logo e o PDF de uma proposta de duas páginas, com 28 itens, foram conferidos e aprovados.

## O que não foi verificado

- **O `cargo-deny` e o `cargo audit` com a exceção do `quick-xml`.** Rodaram na `main` em 2026-12-30 e falharam por essa biblioteca, que vem com o Typst. A [exceção](../security/vulnerability-management.md#4-exceções-ativas) entrou depois e só se confirma no próximo push. O Trivy passou.
- **O envio real de e-mail** e os scripts do Windows com as mudanças deste bloco.
- **Os cenários de navegador no Windows.** Passaram na nuvem, antes das correções da revisão, que só mudaram o desenho do PDF, a mensagem da conta de demonstração e testes.

## Decisões

- **O painel de 12 meses ficou 1 ms acima da meta** de 100 ms, com 20 mil orçamentos numa empresa. Outra consulta foi testada e saiu mais lenta. Se errado: uma tabela de resumo, com migration.
- **Sem JavaScript, "Remover" a logo também pergunta antes.** Se errado: nenhum.
- **Baixar o PDF com mudanças por salvar traz o que está salvo**, e a tela avisa sem apagar o que foi digitado. Se errado: um texto.
- **O texto do PDF só se parte no meio de uma palavra quando ela não cabe na coluna.** Se errado: uma regra do modelo.

## O que a revisão independente achou

Nenhum defeito importante. Estes pontos menores foram corrigidos, cada um com um teste que falhava antes:

1. **Texto por cima da coluna do lado.** Com quantidades de bilhões, unidades longas em maiúsculas ou preços de muitos milhões, uma palavra podia invadir a coluna vizinha. O teste que devia perceber isso usava um total pequeno demais.
2. **Item cortado no fim da página**, quando tinha até 40 quebras de linha e também um parágrafo longo.
3. **Alguns emojis viravam "?"**, como ℹ️ e ▫️. Agora somem, como os outros.
4. **Letras juntas coladas de outro PDF viravam "?"**: "deﬁnição" saía "de?nição". Agora sai "definição".

E três que não eram defeito do produto:

5. **Faltava provar que o PDF de uma proposta vencida ou cancelada leva o aviso.** O código já estava certo, e agora há um teste que compara o arquivo inteiro.
6. **Se a conta de demonstração parasse no meio, a senha se perdia.** A mensagem agora diz como entrar.
7. **Um orçamento feito só de quebras de linha** poderia ocupar o gerador por muito tempo. Medido: cerca de 3,5 vezes o tempo de um normal de 200 itens, e até 185 MB. Pela mesma proporção, a versão final fica dentro do limite de 3 s (estimativa), e não precisou de mudança. O teste dos textos no limite passou a incluir esse caso.

## Pontos em aberto

- **Um PDF baixado antes do cancelamento não muda.** Quem o recebeu continua com uma folha sem aviso. O link, sim, para de funcionar.
- **Baixar o PDF pelo link não entra no histórico da proposta.** Só a visita entra.
- **A memória da API sobe para cerca de 170 MB** depois de muitos PDFs grandes e não volta logo. O limite do contêiner é 512 MB. Vale acompanhar na Etapa 7.
