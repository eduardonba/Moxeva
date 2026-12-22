<!-- Só para testes: tabela com ordenação, seleção, rolagem e os estados vazio e carregando. -->
<script lang="ts">
	import FileText from 'phosphor-svelte/lib/FileText';
	import * as Table from './index.js';

	let {
		state: tableState = 'rows',
		rows = 1,
		onsort
	}: { state?: 'rows' | 'empty' | 'loading'; rows?: number; onsort?: () => void } = $props();
</script>

<Table.Root containerClass="max-h-40">
	<Table.Caption>Propostas</Table.Caption>
	<Table.Header>
		<Table.Row>
			<Table.Head sort="asc" {onsort}>Cliente</Table.Head>
			<Table.Head sort="none" {onsort}>Status</Table.Head>
			<Table.Head numeric>Total</Table.Head>
		</Table.Row>
	</Table.Header>
	<Table.Body>
		{#if tableState === 'empty'}
			<Table.Empty
				columns={3}
				icon={FileText}
				title="Nenhuma proposta"
				description="Crie a primeira proposta."
			/>
		{:else if tableState === 'loading'}
			<Table.Skeleton columns={3} rows={4} />
		{:else}
			{#each { length: rows }, index (index)}
				<Table.Row selected={index === 0}>
					<Table.Cell>Cliente {index + 1}</Table.Cell>
					<Table.Cell>Enviada</Table.Cell>
					<Table.Cell numeric>R$ 1.234,50</Table.Cell>
				</Table.Row>
			{/each}
		{/if}
	</Table.Body>
</Table.Root>
