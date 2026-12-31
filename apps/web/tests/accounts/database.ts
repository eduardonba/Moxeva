/** O banco só destes testes, `app_e2e`. As credenciais vêm do `.env` da raiz ou do ambiente (CI). */
import { spawnSync } from 'node:child_process';
import { existsSync, globSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

export const root = fileURLToPath(new URL('../../../../', import.meta.url));
if (existsSync(`${root}.env`)) process.loadEnvFile(`${root}.env`);

/** Troca o banco da URL. Recusa qualquer servidor que não seja o desta máquina. */
export function e2eDatabase(variable: string): URL {
	const url = new URL(process.env[variable] ?? '');
	if (!['localhost', '127.0.0.1'].includes(url.hostname)) {
		throw new Error(`${variable} precisa apontar para um PostgreSQL local`);
	}
	url.pathname = '/app_e2e';
	return url;
}

/** A conexão da administração do Moxeva: a mesma do dono das tabelas, com o usuário `app_admin`. */
export function adminDatabase(): URL {
	const url = e2eDatabase('MIGRATION_DATABASE_URL');
	url.username = 'app_admin';
	url.password = encodeURIComponent(process.env.APP_ADMIN_PASSWORD ?? '');
	return url;
}

/** O comando que dá e tira o acesso à administração. Nenhuma tela faz isso. */
export function runAdminCommand(action: 'grant' | 'revoke', email: string): void {
	const manifest = `${root}apps/api/Cargo.toml`;
	const args = ['run', '--quiet', '--manifest-path', manifest, '--', 'admin', action, email];
	const env = {
		...process.env,
		API_ENV: 'development',
		MIGRATION_DATABASE_URL: e2eDatabase('MIGRATION_DATABASE_URL').href
	};
	const result = spawnSync('cargo', args, { cwd: root, env, encoding: 'utf8' });
	if (result.status !== 0) throw new Error(result.stderr);
}

/** O instalador do Windows não põe o `psql` no PATH. */
const psql = [
	'psql',
	...globSync('C:/Program Files/PostgreSQL/*/bin/psql.exe').toSorted().reverse()
];

/**
 * Executa SQL como dono das tabelas, para montar o que a tela não consegue, como uma proposta que já
 * venceu. Usa o `psql` desta máquina.
 */
export function runSql(sql: string): void {
	const { href } = e2eDatabase('MIGRATION_DATABASE_URL');
	const args = [href, '-v', 'ON_ERROR_STOP=1', '-q', '-1', '-f', '-'];
	for (const program of psql) {
		const result = spawnSync(program, args, { input: sql, encoding: 'utf8' });
		if (result.error) continue;
		if (result.status !== 0) throw new Error(result.stderr);
		return;
	}
	throw new Error('psql não encontrado. Ele vem com o PostgreSQL ("Command Line Tools").');
}

/** O mesmo, dentro de uma empresa. `address` é o dela, como `/t/atelie-lume`. */
export function runTenantSql(address: string, sql: string): void {
	const tenant = `(SELECT id FROM tenants WHERE slug = '${address.split('/').at(-1)}')`;
	runSql(`
		SET LOCAL row_security = on;
		ALTER TABLE tenants NO FORCE ROW LEVEL SECURITY;
		SELECT set_config('app.tenant_id', ${tenant}::text, true);
		ALTER TABLE tenants FORCE ROW LEVEL SECURITY;
		${sql}
	`);
}
