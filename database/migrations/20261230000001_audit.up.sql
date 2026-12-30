-- Histórico do orçamento em tabela própria e acesso à auditoria (especificação da Etapa 6,
-- seções 5.3, 6 e 7).

-- Dura tanto quanto o orçamento; a auditoria terá prazo. Sem IP nem navegador.
CREATE TABLE budget_events (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL,
  budget_id uuid NOT NULL,
  type text NOT NULL CHECK (type IN ('created', 'updated', 'archived', 'restored')),
  -- Sem chave para pessoas: excluir uma conta não pode mudar uma linha que só aceita inserção.
  actor_user_id uuid,
  changes jsonb,
  created_at timestamptz NOT NULL DEFAULT now(),
  -- Sem chave direta para tenants: apagar a empresa apaga os orçamentos, e eles levam os eventos.
  FOREIGN KEY (tenant_id, budget_id) REFERENCES budgets (tenant_id, id) ON DELETE CASCADE
);

-- Com FORCE, nem a dona das tabelas lê auditoria e orçamentos: a cópia terminaria sem erro e
-- vazia. Vale só até o fim desta transação, que também impede qualquer gravação nas duas.
ALTER TABLE audit_logs NO FORCE ROW LEVEL SECURITY;
ALTER TABLE budgets NO FORCE ROW LEVEL SECURITY;

INSERT INTO budget_events (id, tenant_id, budget_id, type, actor_user_id, changes, created_at)
SELECT a.id, a.tenant_id, a.entity_id, substr(a.action, 8), a.actor_user_id, a.changes, a.created_at
FROM audit_logs a
JOIN budgets b ON b.tenant_id = a.tenant_id AND b.id = a.entity_id
WHERE a.entity_type = 'budget'
  AND a.action IN ('budget.created', 'budget.updated', 'budget.archived', 'budget.restored');

-- Confere antes de confirmar. Qualquer diferença desfaz a migration inteira.
DO $$
DECLARE
  different bigint;
BEGIN
  IF row_security_active('audit_logs') OR row_security_active('budgets')
     OR row_security_active('budget_events') THEN
    RAISE EXCEPTION 'a cópia do histórico não enxerga todas as empresas';
  END IF;
  WITH before AS (
    SELECT a.id, a.tenant_id, a.entity_id, a.action, a.actor_user_id, a.changes, a.created_at
    FROM audit_logs a
    WHERE a.entity_type = 'budget'
      AND a.action IN ('budget.created', 'budget.updated', 'budget.archived', 'budget.restored')
      AND EXISTS (SELECT 1 FROM budgets b WHERE b.tenant_id = a.tenant_id AND b.id = a.entity_id)
  ), after AS (
    SELECT id, tenant_id, budget_id, 'budget.' || type, actor_user_id, changes, created_at
    FROM budget_events
  )
  SELECT count(*) INTO different FROM (
    (TABLE before EXCEPT ALL TABLE after) UNION ALL (TABLE after EXCEPT ALL TABLE before)
  ) d;
  IF different <> 0 THEN
    RAISE EXCEPTION 'o histórico copiado difere do original em % eventos', different;
  END IF;
END;
$$;

ALTER TABLE audit_logs FORCE ROW LEVEL SECURITY;
ALTER TABLE budgets FORCE ROW LEVEL SECURITY;

CREATE INDEX budget_events_budget_idx
  ON budget_events (tenant_id, budget_id, created_at DESC, id DESC);

CREATE TRIGGER budget_events_append_only BEFORE UPDATE OR TRUNCATE ON budget_events
  FOR EACH STATEMENT EXECUTE FUNCTION forbid_change();
-- Um evento só sai junto com o orçamento dele: um DELETE direto roda fora de qualquer gatilho, e a
-- cascata, dentro de um.
CREATE TRIGGER budget_events_only_cascade BEFORE DELETE ON budget_events
  FOR EACH STATEMENT WHEN (pg_trigger_depth() = 0) EXECUTE FUNCTION forbid_change();

ALTER TABLE budget_events ENABLE ROW LEVEL SECURITY;
ALTER TABLE budget_events FORCE ROW LEVEL SECURITY;
CREATE POLICY budget_events_read ON budget_events FOR SELECT TO app_user
  USING (tenant_id = (SELECT app_current_tenant()));
-- A empresa sempre assina o que faz.
CREATE POLICY budget_events_insert ON budget_events FOR INSERT TO app_user
  WITH CHECK (tenant_id = (SELECT app_current_tenant()) AND actor_user_id IS NOT NULL);
GRANT SELECT, INSERT ON budget_events TO app_user;

-- A tela mostra 26 linhas a partir de um ponto, com ou sem assunto e pessoa. Cada índice entrega
-- uma dessas perguntas já em ordem.
CREATE INDEX audit_logs_recent_idx ON audit_logs (tenant_id, created_at DESC, id DESC);
CREATE INDEX audit_logs_action_idx ON audit_logs (tenant_id, action, created_at DESC, id DESC);
CREATE INDEX audit_logs_person_idx
  ON audit_logs (tenant_id, actor_user_id, action, created_at DESC, id DESC);
-- O primeiro é o começo de audit_logs_recent_idx; o segundo só servia ao histórico do orçamento.
DROP INDEX audit_logs_tenant_idx, audit_logs_entity_idx;

INSERT INTO permissions (key, description) VALUES ('audit.read', 'Consultar a auditoria');
INSERT INTO role_permissions (role_key, permission_key) VALUES
  ('owner', 'audit.read'), ('admin', 'audit.read');
