<script lang="ts">
	import { Badge } from '#lib/components/ui/badge/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { Pagination } from '#lib/components/ui/pagination/index.js';
	import { StatusPill } from '#lib/components/ui/status-pill/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import { PROPOSAL_STATUSES, type ProposalStatus } from '#lib/features/proposals/status.js';
	import { formatCurrency } from '#lib/utils/format.js';
	import CatalogSection from './CatalogSection.svelte';
	import Group from './Group.svelte';

	const ROWS: { customer: string; status: ProposalStatus; total: string }[] = [
		{ customer: 'Ateliê Lume', status: 'approved', total: '4820.00' },
		{ customer: 'Oficina Vértice', status: 'sent', total: '1290.50' },
		{ customer: 'Studio Caju', status: 'draft', total: '760.00' }
	];

	let page = $state(2);
</script>

<CatalogSection
	id="dados"
	title="Dados"
	description="Cartão, etiquetas, status de proposta, tabela e paginação."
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
	<Group title="Tabela">
		<div class="w-full overflow-x-auto rounded-lg border border-line">
			<Table.Root>
				<Table.Caption>Propostas recentes</Table.Caption>
				<Table.Header>
					<Table.Row>
						<Table.Head>Cliente</Table.Head>
						<Table.Head>Status</Table.Head>
						<Table.Head numeric>Total</Table.Head>
					</Table.Row>
				</Table.Header>
				<Table.Body>
					{#each ROWS as row (row.customer)}
						<Table.Row>
							<Table.Cell>{row.customer}</Table.Cell>
							<Table.Cell><StatusPill status={row.status} /></Table.Cell>
							<Table.Cell numeric>{formatCurrency(row.total)}</Table.Cell>
						</Table.Row>
					{/each}
				</Table.Body>
			</Table.Root>
		</div>
	</Group>
	<Group title="Paginação">
		<Pagination bind:page total={12} />
	</Group>
</CatalogSection>
