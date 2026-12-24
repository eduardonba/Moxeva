/**
 * Os dois servidores sobem do mesmo build (ver playwright.config.ts):
 * - CATALOG_URL: com UI_CATALOG=enabled, para testar /dev/ui com a CSP real;
 * - PROD_URL: configuração de produção, sem o catálogo.
 */
export const CATALOG_URL = 'http://127.0.0.1:4173';
export const PROD_URL = 'http://127.0.0.1:4174';

/** Ninguém responde nesta porta: esta suíte roda sem a API, mesmo com a de desenvolvimento aberta. */
export const NO_API_URL = 'http://127.0.0.1:4179';
