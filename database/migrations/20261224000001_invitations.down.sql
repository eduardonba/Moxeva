REVOKE UPDATE (role_key), DELETE ON tenant_memberships FROM app_user;
DROP TABLE tenant_invitations;
DROP FUNCTION app_current_token_hash();
