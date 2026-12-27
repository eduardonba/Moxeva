// Mede o JavaScript inicial (gzip) de cada rota a partir do manifesto do build do Vite.
// "Inicial" = entradas do SvelteKit (start, app e o motor dele) + nós de layout e página da rota + todos
// os imports estáticos deles. Imports dinâmicos (ex.: o gráfico) ficam de fora.
// Não conta o nó do layout padrão que o SvelteKit usa quando uma pasta só tem +layout.server.ts
// (caso de /dev/ui): ~140 bytes, e o import dele já está nas entradas.
// Uso: pnpm run build && pnpm run bundle:report (Node 24 executa o TypeScript direto).
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';

const CLIENT = '.svelte-kit/output/client';
const NODES = '.svelte-kit/generated/build/client-optimized/nodes';

/** Rota → arquivos de layout e página que a compõem, do mais externo ao mais interno. */
const ROOT = 'src/routes/+layout.svelte';
const AUTH = 'src/routes/(auth)/+layout.svelte';
const ACCOUNT = 'src/routes/(app)/conta/+layout.svelte';
const TENANTS = 'src/routes/(app)/empresas/+layout.svelte';
const TENANT = 'src/routes/(app)/t/[slug=slug]/+layout.svelte';
/** Página da empresa, a partir da pasta dela. */
const inTenant = (path: string) => [
	ROOT,
	TENANT,
	`src/routes/(app)/t/[slug=slug]/${path}/+page.svelte`
];
const ROUTES: Record<string, string[]> = {
	'/': [ROOT, 'src/routes/+page.svelte'],
	'/entrar': [ROOT, AUTH, 'src/routes/(auth)/entrar/+page.svelte'],
	'/cadastro': [ROOT, AUTH, 'src/routes/(auth)/cadastro/+page.svelte'],
	'/recuperar-senha': [ROOT, AUTH, 'src/routes/(auth)/recuperar-senha/+page.svelte'],
	'/convite': [ROOT, AUTH, 'src/routes/(auth)/convite/+page.svelte'],
	'/conta': [ROOT, ACCOUNT, 'src/routes/(app)/conta/+page.svelte'],
	'/conta/seguranca': [ROOT, ACCOUNT, 'src/routes/(app)/conta/seguranca/+page.svelte'],
	'/empresas': [ROOT, TENANTS, 'src/routes/(app)/empresas/+page.svelte'],
	'/empresas/nova': [ROOT, TENANTS, 'src/routes/(app)/empresas/nova/+page.svelte'],
	'/t/[slug]': [ROOT, TENANT, 'src/routes/(app)/t/[slug=slug]/+page.svelte'],
	'/t/[slug]/clientes': inTenant('clientes'),
	'/t/[slug]/clientes/novo': inTenant('clientes/novo'),
	'/t/[slug]/clientes/[id]': inTenant('clientes/[id=uuid]'),
	'/t/[slug]/clientes/[id]/editar': inTenant('clientes/[id=uuid]/editar'),
	'/t/[slug]/catalogo': inTenant('catalogo'),
	'/t/[slug]/catalogo/novo': inTenant('catalogo/novo'),
	'/t/[slug]/catalogo/[id]': inTenant('catalogo/[id=uuid]'),
	'/t/[slug]/orcamentos': inTenant('orcamentos'),
	'/t/[slug]/orcamentos/novo': inTenant('orcamentos/novo'),
	'/t/[slug]/orcamentos/[id]': inTenant('orcamentos/[id=uuid]'),
	'/t/[slug]/propostas': inTenant('propostas'),
	'/t/[slug]/propostas/[id]': inTenant('propostas/[id=uuid]'),
	'/t/[slug]/membros': inTenant('membros'),
	'/t/[slug]/configuracoes': inTenant('configuracoes'),
	'/p/[token]': [ROOT, 'src/routes/p/[token]/+page.svelte'],
	'/dev/ui': [ROOT, 'src/routes/dev/ui/+page.svelte']
};

type Chunk = { file: string; imports?: string[]; isEntry?: boolean };

const manifest = JSON.parse(readFileSync(join(CLIENT, '.vite/manifest.json'), 'utf8')) as Record<
	string,
	Chunk
>;

/**
 * Chave do manifesto do nó gerado que exporta o componente `source`.
 */
function nodeFor(source: string): string {
	for (const key of Object.keys(manifest)) {
		if (!key.startsWith(NODES)) continue;
		const code = readFileSync(key, 'utf8');
		if (code.includes(`/${source}"`) || code.includes(`/${source}'`)) return key;
	}
	throw new Error(`nenhum nó do build usa ${source}`);
}

function staticClosure(keys: string[]): string[] {
	const seen = new Set<string>();
	const visit = (key: string) => {
		if (seen.has(key)) return;
		seen.add(key);
		for (const dep of manifest[key].imports ?? []) visit(dep);
	};
	keys.forEach(visit);
	return [...seen].map((key) => manifest[key].file).filter((file) => file.endsWith('.js'));
}

// O motor do SvelteKit (client-entry) chega por import dinâmico, mas em toda página.
const entries = Object.keys(manifest).filter(
	(key) =>
		(manifest[key].isEntry && !key.startsWith(NODES)) || key.endsWith('/client/client-entry.js')
);
const gzip = (file: string) => gzipSync(readFileSync(join(CLIENT, file))).length;
const kb = (bytes: number) => `${(bytes / 1024).toFixed(1)} KB`;

const rows = Object.entries(ROUTES).map(([route, sources]) => {
	const files = new Set(staticClosure([...entries, ...sources.map(nodeFor)]));
	const bytes = [...files].reduce((sum, file) => sum + gzip(file), 0);
	return { route, files: files.size, bytes };
});

console.log('| Rota | Arquivos JS | JS inicial (gzip) |');
console.log('|---|---:|---:|');
for (const row of rows) console.log(`| \`${row.route}\` | ${row.files} | ${kb(row.bytes)} |`);
