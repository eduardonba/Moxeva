DELETE FROM role_permissions WHERE permission_key = 'proposals.write';
DELETE FROM permissions WHERE key = 'proposals.write';

DROP TABLE proposal_events, proposals;
DROP FUNCTION guard_proposal(), proposal_state(text, date, timestamptz), app_day_end(date),
  app_today();

-- As permissões por coluna vão junto.
ALTER TABLE tenants
  DROP COLUMN legal_name,
  DROP COLUMN document,
  DROP COLUMN email,
  DROP COLUMN phone,
  DROP COLUMN address,
  DROP COLUMN proposal_terms;
