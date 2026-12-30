-- A escolha de plano de cada empresa se perde. Aplicada de novo, todas voltam ao Grátis.
DELETE FROM role_permissions WHERE permission_key = 'billing.manage';
DELETE FROM permissions WHERE key = 'billing.manage';
DROP INDEX proposals_first_sent_idx;
DROP TRIGGER tenants_subscription ON tenants;
DROP FUNCTION start_subscription();
DROP TABLE subscriptions;
DROP FUNCTION current_plan(text, text, date);
DROP TABLE plans;
