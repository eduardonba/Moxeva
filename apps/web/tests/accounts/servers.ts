import { tmpdir } from 'node:os';
import { join } from 'node:path';

/** Portas próprias, para rodar com o `pnpm dev` e a API de desenvolvimento abertos. */
export const ACCOUNTS_URL = 'http://localhost:4175';
export const ACCOUNTS_API_URL = 'http://127.0.0.1:8085';

/** Pasta em que a API grava os e-mails destes testes. */
export const MAIL_DIR = join(tmpdir(), 'moxeva-e2e-mail');
