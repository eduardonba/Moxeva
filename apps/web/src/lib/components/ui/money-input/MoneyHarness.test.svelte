<!-- Só para testes: MoneyInput com valor vinculado visível. -->
<script lang="ts">
	import { MoneyInput } from './index.js';

	let { initial = null }: { initial?: string | null } = $props();
	// svelte-ignore state_referenced_locally
	let value = $state<string | null>(initial);
</script>

<label for="price">Preço</label>
<MoneyInput id="price" name="price" bind:value />
<output data-testid="bound">{value === null ? 'null' : value}</output>
