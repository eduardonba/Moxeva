-- Criação das roles e do banco da aplicação (ADR-0008).
-- Executar UMA vez, como superusuário do PostgreSQL, com o psql:
--
--   psql -U postgres -v ON_ERROR_STOP=1 -f database/init/01-roles.sql
--
-- As senhas vêm de variáveis de ambiente (ver .env.example). Nada de senha neste arquivo.
--   APP_OWNER_PASSWORD  dono das tabelas, usado só pelas migrations
--   APP_USER_PASSWORD   runtime da API (NOBYPASSRLS, não é dono das tabelas)
--   APP_ADMIN_PASSWORD  pool exclusivo do módulo admin (NOBYPASSRLS)

\getenv app_owner_password APP_OWNER_PASSWORD
\getenv app_user_password APP_USER_PASSWORD
\getenv app_admin_password APP_ADMIN_PASSWORD
\getenv app_db POSTGRES_DB

\if :{?app_owner_password}
\else
  \echo 'Defina APP_OWNER_PASSWORD antes de executar.'
  \quit
\endif
\if :{?app_user_password}
\else
  \echo 'Defina APP_USER_PASSWORD antes de executar.'
  \quit
\endif
\if :{?app_admin_password}
\else
  \echo 'Defina APP_ADMIN_PASSWORD antes de executar.'
  \quit
\endif
\if :{?app_db}
\else
  \set app_db app
\endif

CREATE ROLE app_owner LOGIN PASSWORD :'app_owner_password'
  NOSUPERUSER NOCREATEROLE NOREPLICATION NOBYPASSRLS;
CREATE ROLE app_user LOGIN PASSWORD :'app_user_password'
  NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;
CREATE ROLE app_admin LOGIN PASSWORD :'app_admin_password'
  NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;

-- Permite que as migrations e os testes assumam a role de runtime (SET ROLE app_user)
-- para provar que o RLS funciona sem a camada de aplicação.
GRANT app_user TO app_owner;
GRANT app_admin TO app_owner;

-- No Docker, a imagem do PostgreSQL já criou este banco, em nome do superusuário.
SELECT format('CREATE DATABASE %I ENCODING ''UTF8'' TEMPLATE template0', :'app_db')
WHERE NOT EXISTS (SELECT 1 FROM pg_database WHERE datname = :'app_db') \gexec
ALTER DATABASE :"app_db" OWNER TO app_owner;

\connect :"app_db"

-- No PostgreSQL 15+ o schema public pertence ao dono do banco (app_owner).
REVOKE ALL ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO app_user, app_admin;
-- Privilégios em tabelas são concedidos explicitamente em cada migration.
