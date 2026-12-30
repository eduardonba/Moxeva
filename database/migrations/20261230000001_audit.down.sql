-- Nada se perde: cada evento do histórico continua também na auditoria.
DELETE FROM role_permissions WHERE permission_key = 'audit.read';
DELETE FROM permissions WHERE key = 'audit.read';
CREATE INDEX audit_logs_tenant_idx ON audit_logs (tenant_id, created_at DESC);
CREATE INDEX audit_logs_entity_idx ON audit_logs (tenant_id, entity_type, entity_id, created_at DESC);
DROP INDEX audit_logs_recent_idx, audit_logs_action_idx, audit_logs_person_idx;
DROP TABLE budget_events;
