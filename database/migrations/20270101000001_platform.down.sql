-- Quem administra e as suspensões se perdem: uma empresa suspensa volta a funcionar. A auditoria
-- fica.
DROP INDEX audit_logs_platform_idx;
DROP POLICY audit_platform_select ON audit_logs;
DROP POLICY audit_platform_insert ON audit_logs;
DROP POLICY audit_insert ON audit_logs;
CREATE POLICY audit_insert ON audit_logs FOR INSERT TO app_user
  WITH CHECK (tenant_id IS NULL OR tenant_id = (SELECT app_current_tenant()));
DROP POLICY subscriptions_admin_change ON subscriptions;
DROP POLICY subscriptions_admin ON subscriptions;
DROP POLICY proposals_admin ON proposals;
DROP POLICY customers_admin ON customers;
DROP POLICY invitations_admin ON tenant_invitations;
DROP POLICY memberships_admin ON tenant_memberships;
DROP POLICY tenants_admin ON tenants;
-- Leva os gatilhos das 14 tabelas.
DROP FUNCTION refuse_when_suspended() CASCADE;
DROP TABLE tenant_blocks, platform_sessions, platform_admins;
REVOKE EXECUTE ON FUNCTION current_plan(text, text, date) FROM app_admin;
REVOKE ALL ON plans, users, tenants, tenant_memberships, tenant_invitations, customers, proposals,
  subscriptions, audit_logs FROM app_admin;
