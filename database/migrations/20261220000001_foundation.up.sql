-- Fundação: extensões e funções utilitárias compartilhadas por todas as tabelas.

-- citext: e-mails sem diferenciar maiúsculas. pg_trgm: busca por similaridade.
-- Ambas são "trusted" e podem ser criadas pelo dono do banco, sem superusuário.
CREATE EXTENSION IF NOT EXISTS citext;
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- Mantém updated_at nas tabelas que tiverem o trigger.
CREATE FUNCTION set_updated_at() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  NEW.updated_at := now();
  RETURN NEW;
END;
$$;

-- Tenant da transação atual, definido pela API com set_config('app.tenant_id', $1, true).
--
-- Usado nas policies de RLS. Retorna NULL quando não há contexto, e aí nenhuma linha
-- passa no filtro (fail-closed). O NULLIF é necessário porque, depois que uma transação
-- com SET LOCAL termina, a variável volta como string vazia (e não NULL) naquela conexão,
-- e ''::uuid geraria erro.
CREATE FUNCTION app_current_tenant() RETURNS uuid
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid
$$;

GRANT EXECUTE ON FUNCTION app_current_tenant() TO app_user, app_admin;
