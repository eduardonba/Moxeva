# Resposta a incidentes

Última revisão: 2026-12-21. Plano proporcional a um projeto pequeno; será revisto antes de qualquer uso em produção (Etapa 7).

## 1. O que é um incidente

- Acesso não autorizado a dados de uma empresa, inclusive por outra empresa.
- Vazamento de credenciais, tokens de sessão ou segredos de infraestrutura (inclusive em commit).
- Comprometimento de dependência, imagem ou workflow do CI.
- Indisponibilidade causada por ataque.
- Alteração indevida de permissões ou da trilha de auditoria.

## 2. Severidade

| Nível | Exemplo | Reação |
|---|---|---|
| SEV1 | Dados de uma empresa acessados por terceiros; segredo de produção exposto | Imediata |
| SEV2 | Vulnerabilidade explorável sem evidência de exploração | Mesmo dia |
| SEV3 | Problema de segurança sem impacto em dados | Próximo ciclo de trabalho |

## 3. Etapas

1. **Detectar e registrar.** Abrir um registro (issue privada ou documento local) com data/hora, fonte do alerta e primeiros fatos. Usar o `x-request-id` para correlacionar logs da web e da API.
2. **Conter.**
   - Credencial ou segredo vazado: **rotacionar primeiro**, investigar depois (senhas das roles do banco, chaves, tokens do GitHub).
   - Sessões suspeitas: revogar as sessões do usuário ou de todos (tabela `user_sessions`, a partir da Etapa 4).
   - Link público abusado: revogar o link.
   - Dependência comprometida: fixar a versão anterior e bloquear no `deny.toml`/lockfile.
   - Se necessário, tirar o serviço do ar (`docker compose stop web`): disponibilidade importa menos que confidencialidade.
3. **Investigar.** Logs estruturados (JSON) da API e do web, `audit_logs`, histórico do Git e execuções do CI. Determinar escopo: quais empresas, quais dados, desde quando.
4. **Erradicar e recuperar.** Corrigir a causa, cobrir com teste de regressão, publicar a correção pelo pipeline normal (sem pular verificações) e restaurar dados de backup se houver alteração indevida.
5. **Comunicar.** Empresas afetadas devem ser informadas com o que aconteceu, quais dados e o que foi feito. Havendo dado pessoal envolvido, avaliar a comunicação à ANPD e aos titulares conforme a LGPD (art. 48), com apoio jurídico.
6. **Aprender.** Revisão sem culpados em até 5 dias: linha do tempo, causa raiz, o que funcionou, ações de melhoria. Atualizar `threat-model.md`, `security-checklist.md` e `security-test-results.md`.

## 4. Segredo enviado ao Git por engano

1. Rotacionar o segredo imediatamente: removê-lo do histórico **não** basta, ele já deve ser considerado público.
2. Remover do histórico (`git filter-repo`) se o repositório for público e forçar a atualização, avisando quem tiver clones.
3. Confirmar com Gitleaks que não restaram ocorrências.

## 5. Contatos

| Papel | Contato |
|---|---|
| Responsável técnico | Autor do repositório (perfil no GitHub) |
| Provedor de hospedagem | A definir (D19) |
| Jurídico / LGPD | A definir antes de uso comercial |
