<!-- Só para testes: tabela mínima. -->
<script lang="ts">
	import * as Table from './index.js';
</script>

<Table.Root>
	<Table.Caption>Propostas</Table.Caption>
	<Table.Header>
		<Table.Row>
			<Table.Head>Cliente</Table.Head>
			<Table.Head numeric>Total</Table.Head>
		</Table.Row>
	</Table.Header>
	<Table.Body>
		<Table.Row>
			<Table.Cell>Ateliê Lume</Table.Cell>
			<Table.Cell numeric>R$ 1.234,50</Table.Cell>
		</Table.Row>
	</Table.Body>
</Table.Root>
