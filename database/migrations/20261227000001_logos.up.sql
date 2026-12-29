-- Logo da empresa e índices do painel (especificação da Etapa 5, seções 4.7, 6 e 8).

CREATE TABLE tenant_logos (
  tenant_id uuid PRIMARY KEY REFERENCES tenants ON DELETE CASCADE,
  -- Sempre um PNG feito pela API, nunca o arquivo recebido.
  image bytea NOT NULL CHECK (octet_length(image) BETWEEN 1 AND 1572864),
  updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TRIGGER tenant_logos_updated_at BEFORE UPDATE ON tenant_logos
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE tenant_logos ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_logos FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_logos_active ON tenant_logos TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
-- Quem tem o link vê a logo no documento, enquanto pode ver o documento.
CREATE POLICY tenant_logos_by_link ON tenant_logos FOR SELECT TO app_user
  USING (EXISTS (
    SELECT 1 FROM proposals p
    WHERE p.tenant_id = tenant_logos.tenant_id
      AND p.link_hash = (SELECT app_current_token_hash())
      AND proposal_state(p.status, p.valid_until, p.first_viewed_at) <> 'expired'));

GRANT SELECT, INSERT, DELETE, UPDATE (image) ON tenant_logos TO app_user;

CREATE INDEX budgets_created_idx ON budgets (tenant_id, created_at DESC);
CREATE INDEX proposal_events_recent_idx ON proposal_events (tenant_id, created_at DESC)
  WHERE type IN ('sent', 'viewed', 'approved', 'rejected');
