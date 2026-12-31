<!-- O que a administração fez, do mais novo para o mais antigo. -->
<script lang="ts">
	import ClockCounterClockwise from 'phosphor-svelte/lib/ClockCounterClockwise';
	import { resolve } from '$app/paths';
	import { PageHeader } from '#lib/components/layout/index.js';
	import { EmptyState } from '#lib/components/ui/empty-state/index.js';
	import { Pagination } from '#lib/components/ui/pagination/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import { describeAction } from '#lib/features/platform/platform.js';
	import { formatCount, formatDateTime } from '#lib/utils/format.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const audit = $derived(data.audit);
	const pages = $derived(Math.ceil(audit.total / audit.page_size));
	const address = resolve('/admin/registros');
</script>

<svelte:head>
	<title>{pageTitle('Administração: registros')}</title>
</svelte:head>

<PageHeader
	title="Registros"
	description="Tudo o que foi feito na administração, inclusive abrir a página de uma empresa."
/>

<p role="status" class="text-sm text-fg-muted tabular-nums">
	{formatCount(audit.total, 'registro', 'registros')}
</p>

{#if audit.items.length}
	<ol class="flex max-w-3xl flex-col gap-3 text-sm">
		<!-- Pela posição: um registro não traz identificador, e dois podem ser do mesmo instante. -->
		{#each audit.items as entry, position (position)}
			<li class="flex flex-col gap-0.5">
				<p class="wrap-anywhere">
					<!-- O comando do servidor não sabe quem o digitou. -->
					<span class="font-medium">{entry.by ?? 'Comando no servidor'}</span>
					{describeAction(entry)}{#if entry.tenant}:
						<a
							href={resolve('/admin/empresas/[slug=slug]', { slug: entry.tenant.slug })}
							class="font-medium underline underline-offset-2"
						>
							{entry.tenant.name}
						</a>
						<span class="text-fg-muted">({entry.tenant.slug})</span>
					{/if}
				</p>
				<time datetime={entry.at} class="text-xs text-fg-muted tabular-nums">
					{formatDateTime(entry.at)}
				</time>
			</li>
		{/each}
	</ol>
{:else}
	<EmptyState
		icon={ClockCounterClockwise}
		level={2}
		title="Nada aconteceu ainda"
		description="Cada ação da administração aparece aqui."
	/>
{/if}

{#if pages > 1}
	<Pagination
		page={audit.page}
		total={pages}
		label="Páginas de registros"
		href={(page: number) => (page > 1 ? `${address}?pagina=${page}` : address)}
	/>
{/if}
