-- SOMENTE DESENVOLVIMENTO E CI. Nunca executar em produção.
-- Os testes de integração (#[sqlx::test]) criam um banco efêmero por teste,
-- então a role que roda as migrations precisa de CREATEDB.
--
--   psql -U postgres -v ON_ERROR_STOP=1 -f database/init/02-dev-only.sql

ALTER ROLE app_owner CREATEDB;
