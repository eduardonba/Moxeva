-- Propostas, link do cliente e dados da empresa (especificação da Etapa 5, seções 4.4 a 4.6, 6 e 9).

-- Hoje em São Paulo. now() é o início da transação: um pedido que começou às 23h59 vale.
CREATE FUNCTION app_today() RETURNS date
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT (now() AT TIME ZONE 'America/Sao_Paulo')::date
$$;

-- Último instante do dia em São Paulo. Não é a meia-noite seguinte, que já é outro dia.
CREATE FUNCTION app_day_end(day date) RETURNS timestamptz
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT ((day + 1)::timestamp AT TIME ZONE 'America/Sao_Paulo') - interval '1 microsecond'
$$;

-- Situação mostrada. Definida uma vez só, para lista, filtro, página e painel concordarem.
CREATE FUNCTION proposal_state(status text, valid_until date, first_viewed_at timestamptz)
RETURNS text
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT CASE
    WHEN status <> 'sent' THEN status
    WHEN valid_until < app_today() THEN 'expired'
    WHEN first_viewed_at IS NOT NULL THEN 'viewed'
    ELSE 'sent'
  END
$$;

GRANT EXECUTE ON FUNCTION app_today(), app_day_end(date),
  proposal_state(text, date, timestamptz) TO app_user, app_admin;

ALTER TABLE tenants
  ADD COLUMN legal_name text CHECK (char_length(legal_name) BETWEEN 1 AND 120),
  ADD COLUMN document text CHECK (document ~ '^([0-9]{11}|[0-9A-Z]{12}[0-9]{2})$'),
  ADD COLUMN email citext CHECK (char_length(email::text) BETWEEN 3 AND 254),
  ADD COLUMN phone text CHECK (char_length(phone) BETWEEN 8 AND 30),
  ADD COLUMN address jsonb,
  ADD COLUMN proposal_terms text CHECK (char_length(proposal_terms) BETWEEN 1 AND 10000);

CREATE TABLE proposals (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  budget_id uuid NOT NULL,
  version smallint NOT NULL CHECK (version BETWEEN 1 AND 20),
  status text NOT NULL DEFAULT 'draft'
    CHECK (status IN ('draft', 'sent', 'approved', 'rejected', 'expired', 'canceled')),
  title text NOT NULL CHECK (char_length(title) BETWEEN 1 AND 120),
  intro text CHECK (char_length(intro) BETWEEN 1 AND 5000),
  terms text CHECK (char_length(terms) BETWEEN 1 AND 10000),
  valid_until date,
  -- O que o cliente recebeu, por inteiro (ADR-0019). Um rascunho ainda não tem.
  document jsonb,
  total numeric(14, 2) CHECK (total >= 0),
  -- O link é refeito de link_id com a chave da API. Do link em si, só o SHA-256.
  link_id uuid,
  link_hash bytea UNIQUE CHECK (octet_length(link_hash) = 32),
  sent_by uuid REFERENCES users ON DELETE SET NULL,
  sent_at timestamptz,
  first_viewed_at timestamptz,
  last_viewed_at timestamptz,
  closed_at timestamptz,
  -- Só o cliente, pelo link, preenche o nome. Vazio numa resposta: a empresa registrou.
  decision_name text CHECK (char_length(decision_name) BETWEEN 1 AND 80),
  decision_note text CHECK (char_length(decision_note) BETWEEN 1 AND 1000),
  created_by uuid REFERENCES users ON DELETE SET NULL,
  revision integer NOT NULL DEFAULT 1,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK ((status = 'draft') = (document IS NULL)),
  CHECK ((status = 'draft') = (total IS NULL)),
  CHECK ((status = 'draft') = (sent_at IS NULL)),
  CHECK (status = 'draft' OR valid_until IS NOT NULL),
  CHECK ((status IN ('draft', 'canceled')) = (link_hash IS NULL)),
  CHECK ((link_id IS NULL) = (link_hash IS NULL)),
  CHECK ((status IN ('draft', 'sent')) = (closed_at IS NULL)),
  CHECK (status IN ('approved', 'rejected')
         OR (decision_name IS NULL AND decision_note IS NULL)),
  CHECK ((first_viewed_at IS NULL) = (last_viewed_at IS NULL)),
  CHECK (last_viewed_at >= first_viewed_at),
  CHECK (status <> 'draft' OR first_viewed_at IS NULL),
  UNIQUE (tenant_id, id),
  UNIQUE (tenant_id, budget_id, version),
  -- NO ACTION: orçamento com proposta não se exclui.
  CONSTRAINT proposals_budget_fk
    FOREIGN KEY (tenant_id, budget_id) REFERENCES budgets (tenant_id, id)
);
CREATE UNIQUE INDEX proposals_draft_idx ON proposals (tenant_id, budget_id)
  WHERE status = 'draft';
CREATE UNIQUE INDEX proposals_live_idx ON proposals (tenant_id, budget_id)
  WHERE status IN ('sent', 'approved');

-- A história da proposta, que dura tanto quanto ela. Sem cascata e sem chave para pessoas: as duas
-- mudariam linhas que só aceitam inserção.
CREATE TABLE proposal_events (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL,
  proposal_id uuid NOT NULL,
  type text NOT NULL CHECK (type IN
    ('sent', 'link_replaced', 'viewed', 'approved', 'rejected', 'canceled', 'superseded')),
  -- Vazio: foi alguém com o link.
  actor_user_id uuid,
  ip_hash bytea NOT NULL CHECK (octet_length(ip_hash) = 32),
  user_agent text CHECK (char_length(user_agent) <= 300),
  created_at timestamptz NOT NULL DEFAULT now(),
  FOREIGN KEY (tenant_id, proposal_id) REFERENCES proposals (tenant_id, id)
);
CREATE INDEX proposal_events_proposal_idx
  ON proposal_events (tenant_id, proposal_id, created_at DESC);
-- Só a troca de link se repete.
CREATE UNIQUE INDEX proposal_events_once_idx ON proposal_events (tenant_id, proposal_id, type)
  WHERE type <> 'link_replaced';

CREATE TRIGGER proposal_events_append_only
  BEFORE UPDATE OR DELETE OR TRUNCATE ON proposal_events
  FOR EACH STATEMENT EXECUTE FUNCTION forbid_change();

-- Vale para todos, até para a dona das tabelas: o que foi enviado não muda.
CREATE FUNCTION guard_proposal() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
  by_link boolean := app_current_token_hash() IS NOT NULL;
  in_time boolean := coalesce(OLD.valid_until >= app_today(), false);
  -- Uma coluna nova já nasce congelada, porque não está nesta lista.
  may_change text[] := ARRAY['status', 'link_id', 'link_hash', 'sent_by', 'created_by',
    'first_viewed_at', 'last_viewed_at', 'closed_at', 'decision_name', 'decision_note',
    'updated_at'];
BEGIN
  IF TG_OP = 'DELETE' THEN
    IF OLD.status <> 'draft' THEN
      RAISE EXCEPTION 'proposta enviada não pode ser excluída';
    END IF;
    RETURN OLD;
  END IF;

  -- Excluir a conta de alguém só esvazia o autor.
  IF NEW.created_by IS DISTINCT FROM OLD.created_by AND NEW.created_by IS NOT NULL THEN
    RAISE EXCEPTION 'o autor da proposta não muda';
  END IF;

  IF OLD.status = 'draft' THEN
    IF NEW.status NOT IN ('draft', 'sent') THEN
      RAISE EXCEPTION 'um rascunho só pode ser enviado';
    END IF;
    IF NEW.status = 'sent'
       AND (NEW.valid_until < app_today() OR NEW.first_viewed_at IS NOT NULL) THEN
      RAISE EXCEPTION 'proposta enviada fora das regras';
    END IF;
    RETURN NEW;
  END IF;

  IF to_jsonb(NEW) - may_change IS DISTINCT FROM to_jsonb(OLD) - may_change THEN
    RAISE EXCEPTION 'o conteúdo de uma proposta enviada não muda';
  END IF;
  IF NEW.sent_by IS DISTINCT FROM OLD.sent_by AND NEW.sent_by IS NOT NULL THEN
    RAISE EXCEPTION 'quem enviou a proposta não muda';
  END IF;

  IF NEW.status <> OLD.status AND NOT (OLD.status = 'sent' AND CASE NEW.status
      WHEN 'approved' THEN in_time
      WHEN 'rejected' THEN in_time
      WHEN 'canceled' THEN in_time AND NOT by_link
      WHEN 'expired' THEN NOT in_time AND NOT by_link
      ELSE false END) THEN
    RAISE EXCEPTION 'a proposta não pode ir de % para %', OLD.status, NEW.status;
  END IF;

  IF OLD.status <> 'sent' AND
     (NEW.closed_at, NEW.decision_name, NEW.decision_note, NEW.first_viewed_at,
      NEW.last_viewed_at) IS DISTINCT FROM
     (OLD.closed_at, OLD.decision_name, OLD.decision_note, OLD.first_viewed_at,
      OLD.last_viewed_at) THEN
    RAISE EXCEPTION 'a proposta já foi encerrada';
  END IF;

  IF by_link THEN
    IF (NEW.link_id, NEW.link_hash, NEW.sent_by) IS DISTINCT FROM
       (OLD.link_id, OLD.link_hash, OLD.sent_by) THEN
      RAISE EXCEPTION 'quem tem o link não o troca';
    END IF;
    IF OLD.first_viewed_at IS NOT NULL
       AND NEW.first_viewed_at IS DISTINCT FROM OLD.first_viewed_at THEN
      RAISE EXCEPTION 'a primeira visualização não muda';
    END IF;
  ELSE
    IF NEW.decision_name IS DISTINCT FROM OLD.decision_name THEN
      RAISE EXCEPTION 'só o cliente assina a resposta';
    END IF;
    IF (NEW.first_viewed_at, NEW.last_viewed_at) IS DISTINCT FROM
       (OLD.first_viewed_at, OLD.last_viewed_at) THEN
      RAISE EXCEPTION 'só quem abre o link conta como visualização';
    END IF;
    IF (NEW.link_id, NEW.link_hash) IS DISTINCT FROM (OLD.link_id, OLD.link_hash)
       AND NEW.status <> 'canceled'
       AND NOT (NEW.status = OLD.status
                AND (OLD.status IN ('approved', 'rejected')
                     OR (OLD.status = 'sent' AND in_time))) THEN
      RAISE EXCEPTION 'o link de uma proposta encerrada não muda';
    END IF;
  END IF;
  RETURN NEW;
END;
$$;

-- Gatilhos rodam em ordem alfabética: este vem antes de proposals_updated_at.
CREATE TRIGGER proposals_guard BEFORE UPDATE OR DELETE ON proposals
  FOR EACH ROW EXECUTE FUNCTION guard_proposal();
CREATE TRIGGER proposals_updated_at BEFORE UPDATE ON proposals
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE proposals ENABLE ROW LEVEL SECURITY;
ALTER TABLE proposals FORCE ROW LEVEL SECURITY;
ALTER TABLE proposal_events ENABLE ROW LEVEL SECURITY;
ALTER TABLE proposal_events FORCE ROW LEVEL SECURITY;

CREATE POLICY proposals_active ON proposals TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
-- Quem tem o link lê a própria proposta, e nada mais.
CREATE POLICY proposals_by_link ON proposals FOR SELECT TO app_user
  USING (link_hash = (SELECT app_current_token_hash()));
-- Marca como vista e responde, enquanto está enviada e no prazo.
CREATE POLICY proposals_answer ON proposals FOR UPDATE TO app_user
  USING (link_hash = (SELECT app_current_token_hash())
         AND status = 'sent' AND valid_until >= (SELECT app_today()))
  WITH CHECK (link_hash = (SELECT app_current_token_hash())
              AND (status = 'sent'
                   OR (status IN ('approved', 'rejected') AND decision_name IS NOT NULL)));

CREATE POLICY proposal_events_read ON proposal_events FOR SELECT TO app_user
  USING (tenant_id = (SELECT app_current_tenant()));
-- A empresa sempre assina o que faz, e não inventa uma visualização.
CREATE POLICY proposal_events_company ON proposal_events FOR INSERT TO app_user
  WITH CHECK (tenant_id = (SELECT app_current_tenant())
              AND actor_user_id IS NOT NULL AND type <> 'viewed');
-- Quem tem o link só registra o que a própria proposta já diz que aconteceu.
CREATE POLICY proposal_events_link ON proposal_events FOR INSERT TO app_user
  WITH CHECK (actor_user_id IS NULL AND EXISTS (
    SELECT 1 FROM proposals p
    WHERE p.tenant_id = proposal_events.tenant_id
      AND p.id = proposal_events.proposal_id
      AND p.link_hash = (SELECT app_current_token_hash())
      AND ((proposal_events.type = 'viewed' AND p.first_viewed_at IS NOT NULL)
           OR (proposal_events.type IN ('approved', 'rejected')
               AND proposal_events.type = p.status AND p.decision_name IS NOT NULL))));

-- Toda proposta nasce rascunho: a situação, o documento e o link não entram na criação.
GRANT SELECT, DELETE,
  INSERT (id, tenant_id, budget_id, version, title, intro, terms, valid_until, created_by),
  UPDATE (status, title, intro, terms, valid_until, document, total, link_id, link_hash, sent_by,
          sent_at, first_viewed_at, last_viewed_at, closed_at, decision_name, decision_note,
          revision)
  ON proposals TO app_user;
GRANT SELECT, INSERT ON proposal_events TO app_user;
GRANT UPDATE (legal_name, document, email, phone, address, proposal_terms) ON tenants TO app_user;

INSERT INTO permissions (key, description) VALUES
  ('proposals.write', 'Criar, enviar e encerrar propostas');
INSERT INTO role_permissions (role_key, permission_key) VALUES
  ('owner', 'proposals.write'), ('admin', 'proposals.write'), ('sales', 'proposals.write');
