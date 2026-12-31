/**
 * Sobe a API real para os testes de contas, num banco só dela (`app_e2e`).
 *
 * O banco é criado uma vez e mantido entre execuções: criar outro leva minutos num HD mecânico.
 * Cada cenário usa e-mails próprios.
 */
import { spawn, spawnSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { rmSync } from 'node:fs';
import { adminDatabase, e2eDatabase, root } from '../tests/accounts/database.ts';
import { ACCOUNTS_API_URL, ACCOUNTS_URL, MAIL_DIR } from '../tests/accounts/servers.ts';

function apiDatabase(url: URL): string {
	// Só nestes testes: não espera o disco a cada gravação.
	url.searchParams.set('options', '-c synchronous_commit=off');
	return url.href.replaceAll('+', '%20');
}

const env = {
	...process.env,
	API_ENV: 'development',
	API_BIND_ADDR: new URL(ACCOUNTS_API_URL).host,
	MIGRATION_DATABASE_URL: apiDatabase(e2eDatabase('MIGRATION_DATABASE_URL')),
	DATABASE_URL: apiDatabase(e2eDatabase('DATABASE_URL')),
	ADMIN_DATABASE_URL: apiDatabase(adminDatabase()),
	PUBLIC_APP_ORIGIN: ACCOUNTS_URL,
	SHARE_LINK_KEY: randomBytes(32).toString('hex'),
	MAIL_TRANSPORT: 'file',
	MAIL_DIR,
	RUST_LOG: 'warn'
};
const manifest = `${root}apps/api/Cargo.toml`;
const cargo = ['run', '--quiet', '--manifest-path', manifest, '--'];

rmSync(MAIL_DIR, { recursive: true, force: true });
const migrated = spawnSync('cargo', [...cargo, 'migrate', '--create-db'], {
	cwd: root,
	env,
	stdio: 'inherit'
});
if (migrated.status !== 0) process.exit(migrated.status ?? 1);

const api = spawn('cargo', [...cargo, 'serve'], { cwd: root, env, stdio: 'inherit' });
for (const signal of ['SIGINT', 'SIGTERM'] as const) process.on(signal, () => api.kill(signal));
api.on('exit', (code) => process.exit(code ?? 1));
