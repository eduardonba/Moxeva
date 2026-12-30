# ADR-0007 — Geração de PDF com Typst embutido

- **Status:** aceita (2026-12-20); medida e implementada na Etapa 5, bloco 4 (2026-12-30)

## Contexto
Alternativas: Typst como biblioteca Rust; Chromium headless (Gotenberg, um serviço pesado a mais, com risco de SSRF ao renderizar HTML); `printpdf` (baixo nível, layout manual).

## Decisão
Usar a crate `typst` dentro da API, com templates versionados, fontes embutidas e um resolvedor de arquivos sem acesso à rede nem ao sistema de arquivos.

## Consequências
- (+) Sem processo externo, sem rede, tipografia de qualidade.
- (−) Aumenta o tempo de compilação e o tamanho do binário; a API do Typst muda entre versões.
- Mitigação: crate separado no workspace, versão exata, testes que leem o texto e as páginas do PDF, geração com vagas contadas e espera limitada.

## O que mudou na implementação
- **Pacotes a mais:** `typst-layout`, onde mora o tipo do documento nesta versão, e `comemo`, para esvaziar a memória. Os dois já vinham com o Typst. Ao todo entraram 202 bibliotecas.
- **Não existe timeout da geração.** O Typst não deixa interrompê-la. O limite de 5 s é da espera por uma das 2 vagas, e a vaga só volta quando a geração termina. O que segura o tempo são os limites de itens e de textos.
- **O Typst guarda na memória o que já gerou**, com dados de clientes. Ela é esvaziada depois de cada PDF.
- **O formato acessível (PDF/UA) não é exigido ao gerar**, porque uma letra sem desenho derrubaria o PDF inteiro. Um teste prova que o modelo passa na norma.
- **Letras que a Inter não tem viram "?"**, e emojis somem.

## Medidas

| Medida | Limite | Resultado | Onde |
|---|---:|---:|---|
| Recompilar a API depois de uma mudança comum | 30 s a mais | 13,7 s a mais | Computador de desenvolvimento |
| PDF de 200 itens na versão final | 3 s | 0,61 s | Computador de desenvolvimento |
| PDF de 200 itens, pedido inteiro | 3 s | 0,27 s | Nuvem |
| Memória da API depois de 200 PDFs de 200 itens | — | 170 MB, sem crescer | Nuvem |
| Executável da API na versão final | — | de 13,7 para 49,9 MB | Computador de desenvolvimento |
| Imagem Docker da API | — | de 60 para 113 MB | Nuvem |

Os detalhes estão nos [resultados](../security/security-test-results.md).
