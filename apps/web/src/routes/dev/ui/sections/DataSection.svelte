<script lang="ts">
	import FileText from 'phosphor-svelte/lib/FileText';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import { Pagination } from '#lib/components/ui/pagination/index.js';
	import { StatusPill } from '#lib/components/ui/status-pill/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import { PROPOSAL_STATUSES, type ProposalStatus } from '#lib/features/proposals/status.js';
	import { proposalDocument } from '#lib/features/proposals/proposal.fixture.js';
	import ProposalDocument from '#lib/features/proposals/ProposalDocument.svelte';
	import { formatCurrency } from '#lib/utils/format.js';
	import CatalogSection from './CatalogSection.svelte';
	import Group from './Group.svelte';

	const ROWS: { customer: string; status: ProposalStatus; total: string }[] = [
		{ customer: 'Ateliê Lume', status: 'approved', total: '4820.00' },
		{ customer: 'Oficina Vértice', status: 'sent', total: '1290.50' },
		{ customer: 'Studio Caju', status: 'draft', total: '760.00' }
	];

	const SHEET = proposalDocument({
		version: 2,
		intro: 'Conforme conversamos, segue a proposta.',
		terms: 'Sinal de 50% e o restante na entrega.'
	});

	let page = $state(2);
	let direction = $state<Table.SortDirection>('asc');
	const selected = $state(
		Object.fromEntries(ROWS.map((row) => [row.customer, row.status === 'sent']))
	);

	const rows = $derived(
		ROWS.toSorted(
			(a, b) => a.customer.localeCompare(b.customer, 'pt-BR') * (direction === 'desc' ? -1 : 1)
		)
	);

	function toggleSort() {
		direction = direction === 'asc' ? 'desc' : 'asc';
	}
</script>

<CatalogSection
	id="dados"
	title="Dados"
	description="Cartão, etiquetas, status e documento de proposta, tabela e paginação."
	sample
>
	<Group title="Cartão">
		<Card.Root class="w-full max-w-sm">
			<Card.Header>
				<Card.Title>Propostas aprovadas</Card.Title>
				<Card.Description>Últimos 30 dias</Card.Description>
			</Card.Header>
			<Card.Content>
				<p class="text-2xl font-semibold tabular-nums">{formatCurrency('12480.00')}</p>
			</Card.Content>
		</Card.Root>
	</Group>
	<Group title="Etiquetas">
		<Badge>Rascunho interno</Badge>
		<Badge variant="info">Novo</Badge>
		<Badge variant="success">Pago</Badge>
		<Badge variant="warning">Vence em 2 dias</Badge>
		<Badge variant="danger">Atrasado</Badge>
	</Group>
	<Group title="Status da proposta">
		{#each PROPOSAL_STATUSES as status (status)}
			<StatusPill {status} />
		{/each}
	</Group>
	<Group title="Documento da proposta">
		<div class="w-full"><ProposalDocument document={SHEET} /></div>
	</Group>
	<Group title="Tabela">
		<Table.Root containerClass="max-h-40">
			<Table.Caption>Propostas recentes (o cabeçalho fica fixo ao rolar)</Table.Caption>
			<Table.Header>
				<Table.Row>
					<Table.Head><span class="sr-only">Selecionar</span></Table.Head>
					<Table.Head sort={direction} onsort={toggleSort}>Cliente</Table.Head>
					<Table.Head>Status</Table.Head>
					<Table.Head numeric>Total</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				{#each rows as row (row.customer)}
					<Table.Row selected={selected[row.customer]}>
						<Table.Cell>
							<Checkbox
								bind:checked={selected[row.customer]}
								aria-label={`Selecionar ${row.customer}`}
							/>
						</Table.Cell>
						<Table.Cell>{row.customer}</Table.Cell>
						<Table.Cell><StatusPill status={row.status} /></Table.Cell>
						<Table.Cell numeric>{formatCurrency(row.total)}</Table.Cell>
					</Table.Row>
				{/each}
			</Table.Body>
		</Table.Root>
	</Group>
	<Group title="Tabela vazia">
		<Table.Root>
			<Table.Caption class="sr-only">Propostas, sem resultados</Table.Caption>
			<Table.Header>
				<Table.Row>
					<Table.Head>Cliente</Table.Head>
					<Table.Head numeric>Total</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				<Table.Empty
					columns={2}
					icon={FileText}
					title="Nenhuma proposta encontrada"
					description="Mude os filtros ou crie uma proposta."
				/>
			</Table.Body>
		</Table.Root>
	</Group>
	<Group title="Tabela carregando">
		<Table.Root aria-busy="true">
			<Table.Caption class="sr-only">Propostas, carregando</Table.Caption>
			<Table.Header>
				<Table.Row>
					<Table.Head>Cliente</Table.Head>
					<Table.Head numeric>Total</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				<Table.Skeleton columns={2} rows={3} />
			</Table.Body>
		</Table.Root>
	</Group>
	<Group title="Paginação">
		<Pagination bind:page total={12} />
	</Group>
</CatalogSection>
