-- Planos, assinatura simulada e limites (especificação da Etapa 6, seções 5.1, 6 e 7).

-- Igual para todas as empresas, e por isso sem RLS. A API só lê: um plano muda por migration.
CREATE TABLE plans (
  key text PRIMARY KEY CHECK (key ~ '^[a-z]{1,20}$'),
  name text NOT NULL UNIQUE CHECK (char_length(name) BETWEEN 1 AND 40),
  price_monthly numeric(14, 2) NOT NULL CHECK (price_monthly >= 0),
  max_members integer NOT NULL CHECK (max_members > 0),
  max_customers integer NOT NULL CHECK (max_customers > 0),
  -- Vazio: sem limite do plano.
  max_proposals_month integer CHECK (max_proposals_month > 0),
  -- Do menor para o maior: é o que diz se uma troca sobe ou desce.
  position smallint NOT NULL UNIQUE
);
INSERT INTO plans VALUES
  ('free', 'Grátis', 0, 2, 50, 10, 1),
  ('professional', 'Profissional', 39, 5, 1000, 100, 2),
  ('team', 'Equipe', 99, 20, 10000, NULL, 3);

-- O plano que vale hoje. A troca marcada passa a valer sozinha, sem tarefa agendada.
CREATE FUNCTION current_plan(plan_key text, next_plan_key text, next_plan_on date) RETURNS text
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT CASE WHEN next_plan_on <= app_today() THEN next_plan_key ELSE plan_key END
$$;

CREATE TABLE subscriptions (
  tenant_id uuid PRIMARY KEY REFERENCES tenants ON DELETE CASCADE,
  plan_key text NOT NULL DEFAULT 'free' REFERENCES plans,
  next_plan_key text REFERENCES plans,
  -- Dia em São Paulo.
  next_plan_on date CHECK (extract(day FROM next_plan_on) = 1),
  -- Nada é cobrado. Um provedor de verdade muda esta lista.
  provider text NOT NULL DEFAULT 'simulated' CHECK (provider = 'simulated'),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK ((next_plan_key IS NULL) = (next_plan_on IS NULL)),
  CHECK (next_plan_key <> plan_key)
);

-- Com FORCE, a dona das tabelas não enxerga as empresas: a cópia terminaria sem erro e vazia.
-- Vale só até o fim desta transação.
ALTER TABLE tenants NO FORCE ROW LEVEL SECURITY;
INSERT INTO subscriptions (tenant_id) SELECT id FROM tenants;
DO $$
BEGIN
  IF row_security_active('tenants') OR row_security_active('subscriptions') THEN
    RAISE EXCEPTION 'a migration não enxerga todas as empresas';
  END IF;
  IF (SELECT count(*) FROM tenants) <> (SELECT count(*) FROM subscriptions) THEN
    RAISE EXCEPTION 'há empresa sem assinatura';
  END IF;
END;
$$;
ALTER TABLE tenants FORCE ROW LEVEL SECURITY;

-- Toda empresa nasce com assinatura, seja quem for que a crie. Roda como quem a cria.
CREATE FUNCTION start_subscription() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  INSERT INTO subscriptions (tenant_id) VALUES (NEW.id);
  RETURN NULL;
END;
$$;
CREATE TRIGGER tenants_subscription AFTER INSERT ON tenants
  FOR EACH ROW EXECUTE FUNCTION start_subscription();
CREATE TRIGGER subscriptions_updated_at BEFORE UPDATE ON subscriptions
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE subscriptions ENABLE ROW LEVEL SECURITY;
ALTER TABLE subscriptions FORCE ROW LEVEL SECURITY;
CREATE POLICY subscriptions_active ON subscriptions TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));

GRANT EXECUTE ON FUNCTION current_plan(text, text, date) TO app_user;
GRANT SELECT ON plans TO app_user;
-- Ao criar, só a empresa: o plano é sempre o padrão.
GRANT SELECT, INSERT (tenant_id), UPDATE (plan_key, next_plan_key, next_plan_on)
  ON subscriptions TO app_user;

-- Os orçamentos enviados pela primeira vez no mês. O primeiro envio é sempre o da versão 1.
CREATE INDEX proposals_first_sent_idx ON proposals (tenant_id, sent_at) WHERE version = 1;

INSERT INTO permissions (key, description) VALUES ('billing.manage', 'Trocar o plano');
INSERT INTO role_permissions (role_key, permission_key) VALUES ('owner', 'billing.manage');
