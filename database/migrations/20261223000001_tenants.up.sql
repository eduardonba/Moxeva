-- Empresas, funções e vínculos (especificação da Etapa 4, seções 5 e 6).

-- Catálogos fixos. As mesmas chaves existem no código (modules/tenants/role.rs), e um teste
-- compara os dois.
CREATE TABLE roles (
  key text PRIMARY KEY,
  name text NOT NULL
);
CREATE TABLE permissions (
  key text PRIMARY KEY,
  description text NOT NULL
);
CREATE TABLE role_permissions (
  role_key text NOT NULL REFERENCES roles,
  permission_key text NOT NULL REFERENCES permissions,
  PRIMARY KEY (role_key, permission_key)
);

INSERT INTO roles (key, name) VALUES
  ('owner', 'Dono'),
  ('admin', 'Administrador'),
  ('sales', 'Vendas'),
  ('viewer', 'Leitura');
INSERT INTO permissions (key, description) VALUES
  ('tenant.update', 'Renomear a empresa'),
  ('members.read', 'Ver membros e convites'),
  ('members.manage', 'Convidar, mudar função e remover'),
  ('owners.manage', 'Promover, rebaixar ou remover um Dono');
INSERT INTO role_permissions (role_key, permission_key) VALUES
  ('owner', 'tenant.update'),
  ('owner', 'members.read'),
  ('owner', 'members.manage'),
  ('owner', 'owners.manage'),
  ('admin', 'tenant.update'),
  ('admin', 'members.read'),
  ('admin', 'members.manage');

CREATE TABLE tenants (
  id uuid PRIMARY KEY,
  slug text NOT NULL UNIQUE
    CHECK (char_length(slug) BETWEEN 3 AND 50 AND slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
  name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 80),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TRIGGER tenants_updated_at BEFORE UPDATE ON tenants
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE tenant_memberships (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  user_id uuid NOT NULL REFERENCES users ON DELETE CASCADE,
  role_key text NOT NULL REFERENCES roles,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, user_id)
);
CREATE INDEX tenant_memberships_user_idx ON tenant_memberships (user_id);
CREATE TRIGGER tenant_memberships_updated_at BEFORE UPDATE ON tenant_memberships
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE users ADD COLUMN last_tenant_id uuid REFERENCES tenants ON DELETE SET NULL;
CREATE INDEX users_last_tenant_idx ON users (last_tenant_id) WHERE last_tenant_id IS NOT NULL;

-- Pessoa da transação atual, irmã de app_current_tenant(). Nunca vale junto com ela: abrir um
-- contexto limpa o outro (ADR-0018).
CREATE FUNCTION app_current_user_id() RETURNS uuid
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT NULLIF(current_setting('app.user_id', true), '')::uuid
$$;

ALTER TABLE tenants ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenants FORCE ROW LEVEL SECURITY;
ALTER TABLE tenant_memberships ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_memberships FORCE ROW LEVEL SECURITY;

-- Dentro de uma empresa: lê e grava só o que é dela.
CREATE POLICY tenants_active ON tenants TO app_user
  USING (id = (SELECT app_current_tenant()))
  WITH CHECK (id = (SELECT app_current_tenant()));
CREATE POLICY memberships_active ON tenant_memberships TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));

-- Fora de uma empresa: a pessoa só lê os próprios vínculos e as empresas deles.
CREATE POLICY memberships_mine ON tenant_memberships FOR SELECT TO app_user
  USING (user_id = (SELECT app_current_user_id()));
CREATE POLICY tenants_mine ON tenants FOR SELECT TO app_user
  USING (id IN (SELECT tenant_id FROM tenant_memberships
                WHERE user_id = (SELECT app_current_user_id())));

GRANT EXECUTE ON FUNCTION app_current_user_id() TO app_user, app_admin;
GRANT SELECT ON roles, permissions, role_permissions TO app_user;
-- Só o nome muda: o endereço fica fixo para os links antigos continuarem funcionando.
GRANT SELECT, INSERT, UPDATE (name) ON tenants TO app_user;
-- Mudar função e remover pessoas ainda não existe no código, então o banco também não deixa.
GRANT SELECT, INSERT ON tenant_memberships TO app_user;
