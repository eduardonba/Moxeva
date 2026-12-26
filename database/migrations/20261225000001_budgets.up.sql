-- Orçamentos, itens e numeração (especificação da Etapa 5, seções 4.3, 6.1 e 7).

-- Último número usado por cada empresa. Só cresce: um número excluído não volta.
CREATE TABLE budget_counters (
  tenant_id uuid PRIMARY KEY REFERENCES tenants ON DELETE CASCADE,
  last_number integer NOT NULL CHECK (last_number > 0)
);

CREATE TABLE budgets (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  number integer NOT NULL CHECK (number > 0),
  customer_id uuid NOT NULL,
  title text NOT NULL CHECK (char_length(title) BETWEEN 1 AND 120),
  notes text CHECK (char_length(notes) BETWEEN 1 AND 2000),
  valid_until date,
  discount_kind text CHECK (discount_kind IN ('percent', 'amount')),
  discount_value numeric(14, 2),
  subtotal numeric(14, 2) NOT NULL DEFAULT 0 CHECK (subtotal >= 0),
  discount_total numeric(14, 2) NOT NULL DEFAULT 0 CHECK (discount_total >= 0),
  total numeric(14, 2) NOT NULL DEFAULT 0 CHECK (total >= 0),
  search_text text COLLATE "C" NOT NULL,
  archived_at timestamptz,
  created_by uuid REFERENCES users ON DELETE SET NULL,
  revision integer NOT NULL DEFAULT 1,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  -- O banco refaz a última conta da API.
  CHECK (total = subtotal - discount_total),
  CHECK ((discount_kind IS NULL) = (discount_value IS NULL)),
  CHECK (discount_value > 0 AND (discount_kind <> 'percent' OR discount_value <= 100)),
  UNIQUE (tenant_id, id),
  UNIQUE (tenant_id, number),
  -- NO ACTION: recusa excluir um cliente com orçamento, mas deixa excluir a empresa inteira.
  CONSTRAINT budgets_customer_fk
    FOREIGN KEY (tenant_id, customer_id) REFERENCES customers (tenant_id, id)
);
CREATE INDEX budgets_customer_idx ON budgets (tenant_id, customer_id, number DESC);

CREATE TABLE budget_items (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  budget_id uuid NOT NULL,
  position smallint NOT NULL CHECK (position BETWEEN 1 AND 200),
  catalog_item_id uuid,
  name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
  description text CHECK (char_length(description) BETWEEN 1 AND 500),
  unit text NOT NULL CHECK (char_length(unit) BETWEEN 1 AND 12),
  quantity numeric(12, 3) NOT NULL CHECK (quantity > 0),
  unit_price numeric(14, 2) NOT NULL CHECK (unit_price >= 0),
  discount_kind text CHECK (discount_kind IN ('percent', 'amount')),
  discount_value numeric(14, 2),
  line_total numeric(14, 2) NOT NULL CHECK (line_total >= 0),
  CHECK ((discount_kind IS NULL) = (discount_value IS NULL)),
  CHECK (discount_value > 0 AND (discount_kind <> 'percent' OR discount_value <= 100)),
  UNIQUE (tenant_id, budget_id, position),
  FOREIGN KEY (tenant_id, budget_id) REFERENCES budgets (tenant_id, id) ON DELETE CASCADE,
  CONSTRAINT budget_items_catalog_fk
    FOREIGN KEY (tenant_id, catalog_item_id) REFERENCES catalog_items (tenant_id, id)
);
CREATE INDEX budget_items_catalog_idx ON budget_items (tenant_id, catalog_item_id)
  WHERE catalog_item_id IS NOT NULL;

CREATE INDEX audit_logs_entity_idx
  ON audit_logs (tenant_id, entity_type, entity_id, created_at DESC);

CREATE TRIGGER budgets_updated_at BEFORE UPDATE ON budgets
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE budget_counters ENABLE ROW LEVEL SECURITY;
ALTER TABLE budget_counters FORCE ROW LEVEL SECURITY;
ALTER TABLE budgets ENABLE ROW LEVEL SECURITY;
ALTER TABLE budgets FORCE ROW LEVEL SECURITY;
ALTER TABLE budget_items ENABLE ROW LEVEL SECURITY;
ALTER TABLE budget_items FORCE ROW LEVEL SECURITY;

CREATE POLICY budget_counters_active ON budget_counters TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
CREATE POLICY budgets_active ON budgets TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
CREATE POLICY budget_items_active ON budget_items TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));

-- O contador não se apaga, o número não muda, e os itens são regravados inteiros.
GRANT SELECT, INSERT, UPDATE (last_number) ON budget_counters TO app_user;
GRANT SELECT, INSERT, DELETE,
  UPDATE (customer_id, title, notes, valid_until, discount_kind, discount_value, subtotal,
          discount_total, total, search_text, archived_at, revision)
  ON budgets TO app_user;
GRANT SELECT, INSERT, DELETE ON budget_items TO app_user;

INSERT INTO permissions (key, description) VALUES
  ('budgets.write', 'Criar e mudar orçamentos');
INSERT INTO role_permissions (role_key, permission_key) VALUES
  ('owner', 'budgets.write'), ('admin', 'budgets.write'), ('sales', 'budgets.write');
