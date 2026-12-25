# ADR-0019 — Proposta congelada num documento, com link que pode ser copiado de novo

- **Status:** aceita (2026-12-24)
- **Muda em parte:** ADR-0006 (itens da proposta e módulos do catálogo), ADR-0018 (o contexto de link deixa de ser só leitura) e a solução de link prevista no relatório da Etapa 1, seção 6.2

## Contexto

A Etapa 1 previa `proposal_items`, com a mesma estrutura dos itens do orçamento, e `proposal_share_links`, com vários links por proposta. Depois ficou decidido que toda proposta nasce de um orçamento, então ela não precisa de editor de itens próprio.

Uma proposta enviada não pode mudar, é sempre lida inteira e é aberta por alguém sem conta. Com tabelas separadas, a regra de isolamento do link teria de alcançar itens, cliente e empresa.

O plano também guardava só o hash do link, o que é seguro, mas faria o link aparecer uma única vez. Quem vende por WhatsApp precisa copiá-lo de novo.

## Decisão

- **Documento congelado.** Ao gerar o link, textos, itens, totais e os dados exibidos da empresa e do cliente são gravados em `proposals.document` (`jsonb`), com os valores em texto decimal. Um gatilho no banco impede mudanças e exclusão depois disso. O total também fica numa coluna `numeric`, para o painel.
- **Um link por vez, recalculável.** O token é o HMAC-SHA256 de um identificador sorteado com uma chave do servidor (`SHARE_LINK_KEY`). O banco guarda o identificador e o SHA-256 do token. Trocar o link sorteia outro identificador.
- **O contexto de link do RLS ganha escrita mínima.** Ele responde à própria proposta enquanto ela estiver enviada e dentro da validade, e registra os eventos dela. O código que atende o público nunca abre o contexto da empresa.
- **Um módulo `catalog`** no lugar das duas fachadas `products` e `services`, que só repassariam chamadas. A tabela única da ADR-0006 continua.

## Alternativas

- **`proposal_items`:** daria para somar itens de propostas em SQL, mas os itens do orçamento já permitem isso. Exigiria políticas de link em mais tabelas.
- **Guardar o link no banco, em texto ou cifrado:** em texto, quem copiasse o banco abriria todas as propostas. Cifrado, seria preciso uma biblioteca a mais para o mesmo resultado do HMAC.
- **Abrir o contexto da empresa depois de conferir o link**, como no convite: um erro no código público alcançaria a empresa inteira.

## Consequências

- (+) A regra de isolamento do link é uma condição sobre uma linha, testável direto no banco.
- (+) O conteúdo aprovado é exatamente o que está guardado, sem depender de outras tabelas.
- (−) Mudar o formato do documento no futuro exige continuar lendo o antigo. Por isso ele leva um número de formato.
- (−) A chave vira um segredo a proteger. Se vazar **junto** com o banco, os links ativos ficam expostos. Se for trocada, os links já enviados continuam abrindo, mas para copiá-los de novo é preciso trocar o link.
