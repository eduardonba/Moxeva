-- Administração do Moxeva e suspensão de empresas (especificação da Etapa 6, seções 5.2 e 7).

-- Quem administra o Moxeva. Só o comando do servidor grava, com a dona das tabelas. Sem cascata: a
-- conta de quem administra não some antes de o acesso ser retirado.
CREATE TABLE platform_admins (
  user_id uuid PRIMARY KEY REFERENCES users,
  granted_at timestamptz NOT NULL DEFAULT now()
);

-- Some com a sessão comum e com o acesso. Uma por sessão comum.
CREATE TABLE platform_sessions (
  token_hash bytea PRIMARY KEY CHECK (octet_length(token_hash) = 32),
  user_id uuid NOT NULL REFERENCES platform_admins ON DELETE CASCADE,
  session_id uuid NOT NULL UNIQUE REFERENCES user_sessions ON DELETE CASCADE,
  created_at timestamptz NOT NULL DEFAULT now(),
  last_seen_at timestamptz NOT NULL DEFAULT now(),
  expires_at timestamptz NOT NULL DEFAULT now() + interval '8 hours',
  CHECK (expires_at <= created_at + interval '8 hours')
);
CREATE INDEX platform_sessions_user_idx ON platform_sessions (user_id);

-- O que impede uma empresa de mudar os próprios dados. O encerramento entra no bloco 4.
CREATE TABLE tenant_blocks (
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  kind text NOT NULL CHECK (kind = 'suspended'),
  reason text NOT NULL CHECK (reason IN ('abuse', 'security', 'court_order', 'other')),
  since timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, kind)
);
ALTER TABLE tenant_blocks ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_blocks FORCE ROW LEVEL SECURITY;

-- A API comum só lê: de dentro da empresa, por quem participa dela e por quem tem um link dela.
CREATE POLICY tenant_blocks_active ON tenant_blocks FOR SELECT TO app_user
  USING (tenant_id = (SELECT app_current_tenant()));
CREATE POLICY tenant_blocks_mine ON tenant_blocks FOR SELECT TO app_user
  USING (tenant_id IN (SELECT tenant_id FROM tenant_memberships
                       WHERE user_id = (SELECT app_current_user_id())));
CREATE POLICY tenant_blocks_by_link ON tenant_blocks FOR SELECT TO app_user
  USING (tenant_id IN (SELECT tenant_id FROM proposals
                       WHERE link_hash = (SELECT app_current_token_hash())));
GRANT SELECT ON tenant_blocks TO app_user;

-- Segunda barreira, além da conferência da API: pega o pedido que já estava em andamento e o que
-- não passa por ela, como o aceite de um convite. O RLS só mostra a empresa do contexto.
CREATE FUNCTION refuse_when_suspended() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF current_user = 'app_user'
     AND EXISTS (SELECT 1 FROM tenant_blocks WHERE kind = 'suspended') THEN
    RAISE EXCEPTION 'a empresa está suspensa' USING ERRCODE = 'MX001';
  END IF;
  RETURN NULL;
END;
$$;
-- Sair da empresa continua possível: apaga o vínculo e cancela os convites de quem sai. Por isso
-- estas duas não conferem DELETE nem revoked_at.
CREATE TRIGGER tenant_memberships_suspended BEFORE INSERT OR UPDATE ON tenant_memberships
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER tenant_invitations_suspended BEFORE INSERT OR UPDATE OF accepted_at
  ON tenant_invitations FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER tenants_suspended BEFORE UPDATE ON tenants
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER subscriptions_suspended BEFORE INSERT OR UPDATE OR DELETE ON subscriptions
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER tenant_logos_suspended BEFORE INSERT OR UPDATE OR DELETE ON tenant_logos
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER customers_suspended BEFORE INSERT OR UPDATE OR DELETE ON customers
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER customer_contacts_suspended BEFORE INSERT OR UPDATE OR DELETE ON customer_contacts
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER catalog_items_suspended BEFORE INSERT OR UPDATE OR DELETE ON catalog_items
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER budget_counters_suspended BEFORE INSERT OR UPDATE OR DELETE ON budget_counters
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER budgets_suspended BEFORE INSERT OR UPDATE OR DELETE ON budgets
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER budget_items_suspended BEFORE INSERT OR UPDATE OR DELETE ON budget_items
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER budget_events_suspended BEFORE INSERT OR UPDATE OR DELETE ON budget_events
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER proposals_suspended BEFORE INSERT OR UPDATE OR DELETE ON proposals
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER proposal_events_suspended BEFORE INSERT OR UPDATE OR DELETE ON proposal_events
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();

-- O que a administração alcança, coluna por coluna. app_owner participa de app_admin e herdaria
-- estas regras; a condição sobre current_user mantém o FORCE valendo para ela (ADR-0018).
CREATE POLICY tenants_admin ON tenants FOR SELECT TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY memberships_admin ON tenant_memberships FOR SELECT TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY invitations_admin ON tenant_invitations FOR SELECT TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY customers_admin ON customers FOR SELECT TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY proposals_admin ON proposals FOR SELECT TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY subscriptions_admin ON subscriptions FOR SELECT TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY subscriptions_admin_change ON subscriptions FOR UPDATE TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY tenant_blocks_admin ON tenant_blocks TO app_admin
  USING (current_user = 'app_admin' AND kind = 'suspended')
  WITH CHECK (current_user = 'app_admin' AND kind = 'suspended');

GRANT EXECUTE ON FUNCTION current_plan(text, text, date) TO app_admin;
GRANT SELECT ON plans TO app_admin;
GRANT SELECT (id, name, email) ON users TO app_admin;
GRANT SELECT (id, slug, name, created_at) ON tenants TO app_admin;
GRANT SELECT (tenant_id, user_id, role_key) ON tenant_memberships TO app_admin;
-- Só o que basta para contar.
GRANT SELECT (tenant_id, accepted_at, revoked_at, expires_at) ON tenant_invitations TO app_admin;
GRANT SELECT (tenant_id, archived_at) ON customers TO app_admin;
GRANT SELECT (tenant_id, version, sent_at) ON proposals TO app_admin;
GRANT SELECT (tenant_id, plan_key, next_plan_key, next_plan_on),
  UPDATE (plan_key, next_plan_key, next_plan_on) ON subscriptions TO app_admin;
GRANT SELECT, INSERT (tenant_id, kind, reason), UPDATE (reason), DELETE
  ON tenant_blocks TO app_admin;
GRANT SELECT ON platform_admins TO app_admin;
GRANT SELECT, INSERT (token_hash, user_id, session_id),
  UPDATE (token_hash, created_at, last_seen_at, expires_at), DELETE
  ON platform_sessions TO app_admin;

-- Auditoria. Cada ação da administração tem uma linha dela, sem empresa e com quem fez. As três que
-- a empresa pode ver ganham outra, na trilha da empresa, sem o nome, o IP e o navegador.
DROP POLICY audit_insert ON audit_logs;
CREATE POLICY audit_insert ON audit_logs FOR INSERT TO app_user
  WITH CHECK ((tenant_id IS NULL OR tenant_id = (SELECT app_current_tenant()))
              AND NOT starts_with(action, 'platform.'));
CREATE POLICY audit_platform_insert ON audit_logs FOR INSERT TO app_admin
  WITH CHECK (current_user = 'app_admin' AND CASE
    WHEN tenant_id IS NULL THEN starts_with(action, 'platform.')
      -- O comando do servidor não sabe quem o digitou.
      AND (actor_user_id IS NOT NULL
           OR action IN ('platform.admin_granted', 'platform.admin_revoked'))
    ELSE action IN ('platform.plan_changed', 'platform.tenant_suspended',
                    'platform.tenant_reactivated')
      AND actor_user_id IS NULL AND ip_hash IS NULL AND user_agent IS NULL
      AND request_id IS NULL
  END);
CREATE POLICY audit_platform_select ON audit_logs FOR SELECT TO app_admin
  USING (current_user = 'app_admin'
         AND tenant_id IS NULL AND starts_with(action, 'platform.'));
GRANT SELECT (id, tenant_id, actor_user_id, action, entity_type, entity_id, changes, created_at),
  INSERT ON audit_logs TO app_admin;
CREATE INDEX audit_logs_platform_idx ON audit_logs (created_at DESC, id DESC)
  WHERE tenant_id IS NULL AND starts_with(action, 'platform.');
