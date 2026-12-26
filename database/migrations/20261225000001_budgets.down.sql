DROP INDEX audit_logs_entity_idx;
DELETE FROM role_permissions WHERE permission_key = 'budgets.write';
DELETE FROM permissions WHERE key = 'budgets.write';
DROP TABLE budget_items;
DROP TABLE budgets;
DROP TABLE budget_counters;
