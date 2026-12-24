-- Convites por e-mail e mudança de vínculos (especificação da Etapa 4, seções 4.6, 4.7 e 6).

CREATE TABLE tenant_invitations (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  email citext NOT NULL CHECK (char_length(email::text) BETWEEN 3 AND 254),
  role_key text NOT NULL REFERENCES roles,
  -- SHA-256 do link. O link em si só existe no e-mail.
  token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
  invited_by uuid NOT NULL REFERENCES users ON DELETE CASCADE,
  expires_at timestamptz NOT NULL,
  accepted_at timestamptz,
  revoked_at timestamptz,
  created_at timestamptz NOT NULL DEFAULT now(),
  CHECK (accepted_at IS NULL OR revoked_at IS NULL)
);
-- Um convite em aberto por e-mail em cada empresa. Um vencido continua em aberto até alguém
-- reenviar ou cancelar.
CREATE UNIQUE INDEX tenant_invitations_open_idx ON tenant_invitations (tenant_id, email)
  WHERE accepted_at IS NULL AND revoked_at IS NULL;
CREATE INDEX tenant_invitations_inviter_idx ON tenant_invitations (invited_by);

-- Link da transação atual, irmã de app_current_tenant() e app_current_user_id(). Nunca vale junto
-- com elas (ADR-0018).
CREATE FUNCTION app_current_token_hash() RETURNS bytea
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT decode(NULLIF(current_setting('app.token_hash', true), ''), 'hex')
$$;

ALTER TABLE tenant_invitations ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_invitations FORCE ROW LEVEL SECURITY;

-- Dentro de uma empresa: lê e grava só o que é dela.
CREATE POLICY invitations_active ON tenant_invitations TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
-- Quem tem o link lê o próprio convite, e nada mais.
CREATE POLICY invitations_by_token ON tenant_invitations FOR SELECT TO app_user
  USING (token_hash = (SELECT app_current_token_hash()));

GRANT EXECUTE ON FUNCTION app_current_token_hash() TO app_user;
-- Depois de enviado, o convite só pode ser aceito ou cancelado.
GRANT SELECT, INSERT, UPDATE (accepted_at, revoked_at) ON tenant_invitations TO app_user;
-- Do vínculo, só a função muda: trocar a pessoa seria entrar no lugar de alguém.
GRANT UPDATE (role_key), DELETE ON tenant_memberships TO app_user;
