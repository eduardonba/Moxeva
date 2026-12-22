-- Contas, sessões, tokens de e-mail e auditoria (especificação da Etapa 4, seção 6).

CREATE TABLE users (
  id uuid PRIMARY KEY,
  email citext NOT NULL UNIQUE CHECK (char_length(email::text) BETWEEN 3 AND 254),
  name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 80),
  password_hash text NOT NULL,
  password_changed_at timestamptz NOT NULL DEFAULT now(),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TRIGGER users_updated_at BEFORE UPDATE ON users
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE user_sessions (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users ON DELETE CASCADE,
  token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
  created_at timestamptz NOT NULL DEFAULT now(),
  last_seen_at timestamptz NOT NULL DEFAULT now(),
  idle_expires_at timestamptz NOT NULL,
  absolute_expires_at timestamptz NOT NULL,
  ip inet NOT NULL,
  user_agent text CHECK (char_length(user_agent) <= 300)
);
CREATE INDEX user_sessions_user_idx ON user_sessions (user_id);
CREATE INDEX user_sessions_expiry_idx ON user_sessions (idle_expires_at);

CREATE TABLE auth_tokens (
  id uuid PRIMARY KEY,
  purpose text NOT NULL CHECK (purpose IN ('signup', 'password_reset')),
  email citext,
  user_id uuid REFERENCES users ON DELETE CASCADE,
  token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
  expires_at timestamptz NOT NULL,
  used_at timestamptz,
  created_at timestamptz NOT NULL DEFAULT now(),
  CHECK ((purpose = 'signup' AND email IS NOT NULL AND user_id IS NULL)
      OR (purpose = 'password_reset' AND user_id IS NOT NULL AND email IS NULL))
);
CREATE INDEX auth_tokens_expiry_idx ON auth_tokens (expires_at);

-- Sem chaves estrangeiras: o registro sobrevive à exclusão da pessoa ou da empresa.
CREATE TABLE audit_logs (
  id uuid PRIMARY KEY,
  tenant_id uuid,
  actor_user_id uuid,
  action text NOT NULL CHECK (char_length(action) <= 60),
  entity_type text,
  entity_id uuid,
  changes jsonb,
  ip_hash bytea,
  user_agent text CHECK (char_length(user_agent) <= 300),
  request_id uuid,
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX audit_logs_tenant_idx ON audit_logs (tenant_id, created_at DESC);
CREATE INDEX audit_logs_actor_idx ON audit_logs (actor_user_id, created_at DESC);

ALTER TABLE audit_logs ENABLE ROW LEVEL SECURITY;
ALTER TABLE audit_logs FORCE ROW LEVEL SECURITY;
CREATE POLICY audit_insert ON audit_logs FOR INSERT TO app_user
  WITH CHECK (tenant_id IS NULL OR tenant_id = (SELECT app_current_tenant()));
CREATE POLICY audit_select ON audit_logs FOR SELECT TO app_user
  USING (tenant_id = (SELECT app_current_tenant()));

CREATE FUNCTION forbid_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  RAISE EXCEPTION '% aceita apenas inserção', TG_TABLE_NAME;
END;
$$;
CREATE TRIGGER audit_logs_append_only BEFORE UPDATE OR DELETE OR TRUNCATE ON audit_logs
  FOR EACH STATEMENT EXECUTE FUNCTION forbid_change();

GRANT SELECT, INSERT, UPDATE ON users TO app_user;
GRANT SELECT, INSERT, UPDATE, DELETE ON user_sessions, auth_tokens TO app_user;
GRANT SELECT, INSERT ON audit_logs TO app_user;
