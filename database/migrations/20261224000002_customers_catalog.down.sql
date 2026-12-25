DELETE FROM role_permissions WHERE permission_key IN ('customers.write', 'catalog.write');
DELETE FROM permissions WHERE key IN ('customers.write', 'catalog.write');
DROP TABLE catalog_items;
DROP TABLE customer_contacts;
DROP TABLE customers;
