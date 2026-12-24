ALTER TABLE users DROP COLUMN last_tenant_id;
DROP TABLE tenant_memberships, tenants, role_permissions, permissions, roles;
DROP FUNCTION app_current_user_id();
