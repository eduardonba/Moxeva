-- Clientes, contatos e catálogo (especificação da Etapa 5, seções 4.1, 4.2 e 6).

CREATE TABLE customers (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  kind text NOT NULL CHECK (kind IN ('person', 'company')),
  name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
  -- Só letras e números. Pessoa tem CPF e empresa tem CNPJ, que pode ter letras.
  document text CHECK ((kind = 'person' AND document ~ '^[0-9]{11}$')
                    OR (kind = 'company' AND document ~ '^[0-9A-Z]{12}[0-9]{2}$')),
  email citext CHECK (char_length(email::text) BETWEEN 3 AND 254),
  phone text CHECK (char_length(phone) BETWEEN 8 AND 30),
  address jsonb,
  notes text CHECK (char_length(notes) BETWEEN 1 AND 2000),
  -- Nome, documento, e-mail e telefone sem acento nem pontuação. A API preenche.
  search_text text COLLATE "C" NOT NULL,
  archived_at timestamptz,
  -- Sobe a cada edição. Quem edita uma versão antiga é avisado.
  revision integer NOT NULL DEFAULT 1,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  -- Para as outras tabelas apontarem para um cliente da mesma empresa.
  UNIQUE (tenant_id, id)
);
CREATE UNIQUE INDEX customers_document_idx ON customers (tenant_id, document)
  WHERE document IS NOT NULL;
CREATE INDEX customers_search_idx ON customers (tenant_id, search_text, id);

CREATE TABLE customer_contacts (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  customer_id uuid NOT NULL,
  name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
  role text CHECK (char_length(role) BETWEEN 1 AND 80),
  email citext CHECK (char_length(email::text) BETWEEN 3 AND 254),
  phone text CHECK (char_length(phone) BETWEEN 8 AND 30),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  FOREIGN KEY (tenant_id, customer_id) REFERENCES customers (tenant_id, id) ON DELETE CASCADE
);
CREATE INDEX customer_contacts_customer_idx ON customer_contacts (tenant_id, customer_id);

CREATE TABLE catalog_items (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  kind text NOT NULL CHECK (kind IN ('product', 'service')),
  code text CHECK (char_length(code) BETWEEN 1 AND 40),
  name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
  description text CHECK (char_length(description) BETWEEN 1 AND 500),
  unit text NOT NULL CHECK (char_length(unit) BETWEEN 1 AND 12),
  unit_price numeric(14, 2) NOT NULL CHECK (unit_price >= 0),
  search_text text COLLATE "C" NOT NULL,
  archived_at timestamptz,
  revision integer NOT NULL DEFAULT 1,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, id)
);
CREATE UNIQUE INDEX catalog_items_code_idx ON catalog_items (tenant_id, lower(code))
  WHERE code IS NOT NULL;
CREATE INDEX catalog_items_search_idx ON catalog_items (tenant_id, search_text, id);

CREATE TRIGGER customers_updated_at BEFORE UPDATE ON customers
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER customer_contacts_updated_at BEFORE UPDATE ON customer_contacts
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER catalog_items_updated_at BEFORE UPDATE ON catalog_items
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE customers ENABLE ROW LEVEL SECURITY;
ALTER TABLE customers FORCE ROW LEVEL SECURITY;
ALTER TABLE customer_contacts ENABLE ROW LEVEL SECURITY;
ALTER TABLE customer_contacts FORCE ROW LEVEL SECURITY;
ALTER TABLE catalog_items ENABLE ROW LEVEL SECURITY;
ALTER TABLE catalog_items FORCE ROW LEVEL SECURITY;

CREATE POLICY customers_active ON customers TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
CREATE POLICY customer_contacts_active ON customer_contacts TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
CREATE POLICY catalog_items_active ON catalog_items TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));

-- Só as colunas editáveis: um cadastro nunca muda de empresa, nem um contato de cliente.
GRANT SELECT, INSERT, DELETE,
  UPDATE (kind, name, document, email, phone, address, notes, search_text, archived_at, revision)
  ON customers TO app_user;
GRANT SELECT, INSERT, DELETE, UPDATE (name, role, email, phone) ON customer_contacts TO app_user;
GRANT SELECT, INSERT, DELETE,
  UPDATE (kind, code, name, description, unit, unit_price, search_text, archived_at, revision)
  ON catalog_items TO app_user;

INSERT INTO permissions (key, description) VALUES
  ('customers.write', 'Cadastrar e mudar clientes'),
  ('catalog.write', 'Cadastrar e mudar produtos e serviços');
INSERT INTO role_permissions (role_key, permission_key) VALUES
  ('owner', 'customers.write'), ('admin', 'customers.write'), ('sales', 'customers.write'),
  ('owner', 'catalog.write'), ('admin', 'catalog.write');
