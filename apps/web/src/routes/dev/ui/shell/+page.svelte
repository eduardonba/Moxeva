<!-- Exemplo da área logada em tela cheia (catálogo). Dados de exemplo, rotulados. -->
<script lang="ts">
	import ChartLine from 'phosphor-svelte/lib/ChartLine';
	import FileText from 'phosphor-svelte/lib/FileText';
	import Gear from 'phosphor-svelte/lib/Gear';
	import House from 'phosphor-svelte/lib/House';
	import Package from 'phosphor-svelte/lib/Package';
	import Receipt from 'phosphor-svelte/lib/Receipt';
	import Users from 'phosphor-svelte/lib/Users';
	import { resolve } from '$app/paths';
	import {
		AppShell,
		Breadcrumbs,
		PageHeader,
		type NavSection
	} from '#lib/components/layout/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Pagination } from '#lib/components/ui/pagination/index.js';
	import * as Table from '#lib/components/ui/table/index.js';

	const base = resolve('/dev/ui/shell');
	const nav: NavSection[] = [
		{
			items: [
				{ label: 'Início', href: `${base}#inicio`, icon: House },
				{ label: 'Painel', href: `${base}#painel`, icon: ChartLine }
			]
		},
		{
			label: 'Comercial',
			items: [
				{ label: 'Clientes', href: `${base}#clientes`, icon: Users },
				{ label: 'Catálogo', href: `${base}#catalogo`, icon: Package },
				{ label: 'Orçamentos', href: `${base}#orcamentos`, icon: Receipt },
				{ label: 'Propostas', href: `${base}#propostas`, icon: FileText }
			]
		},
		{ label: 'Empresa', items: [{ label: 'Configurações', href: `${base}#config`, icon: Gear }] }
	];

	const CUSTOMERS = [
		{ name: 'Ateliê Lume', email: 'contato@atelielume.example', proposals: 4 },
		{ name: 'Oficina Vértice', email: 'ola@vertice.example', proposals: 2 },
		{ name: 'Studio Caju', email: 'studio@caju.example', proposals: 1 }
	];

	let page = $state(1);
</script>

<AppShell {nav} currentPath={`${base}#clientes`}>
	{#snippet tenant()}
		<span class="truncate text-sm text-fg-muted">Ateliê Lume</span>
	{/snippet}
	<Breadcrumbs items={[{ label: 'Comercial' }, { label: 'Clientes' }]} />
	<PageHeader title="Clientes" description="Pessoas e empresas que você atende.">
		{#snippet actions()}<Button variant="primary">Novo cliente</Button>{/snippet}
	</PageHeader>
	<div class="flex items-center gap-2"><Badge>Exemplo</Badge></div>
	<div class="overflow-x-auto rounded-lg border border-line bg-surface">
		<Table.Root>
			<Table.Caption class="sr-only">Clientes de exemplo</Table.Caption>
			<Table.Header>
				<Table.Row>
					<Table.Head>Nome</Table.Head>
					<Table.Head>E-mail</Table.Head>
					<Table.Head numeric>Propostas</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				{#each CUSTOMERS as customer (customer.name)}
					<Table.Row>
						<Table.Cell>{customer.name}</Table.Cell>
						<Table.Cell>{customer.email}</Table.Cell>
						<Table.Cell numeric>{customer.proposals}</Table.Cell>
					</Table.Row>
				{/each}
			</Table.Body>
		</Table.Root>
	</div>
	<Pagination bind:page total={3} />
</AppShell>
