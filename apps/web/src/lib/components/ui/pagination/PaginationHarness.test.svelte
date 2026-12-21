<!-- Só para testes: Pagination com página vinculada visível. -->
<script lang="ts">
	import { Pagination } from './index.js';

	let { total = 10, initial = 1 }: { total?: number; initial?: number } = $props();
	// svelte-ignore state_referenced_locally
	let page = $state(initial);
</script>

<Pagination bind:page {total} />
<output data-testid="page">{page}</output>
