<!-- Só para testes: quantidade com rótulo e valor vinculado. -->
<script lang="ts">
	import { formatQuantity, parseQuantity, quantityError } from '#lib/utils/decimal.js';
	import { DecimalInput } from './index.js';

	let { initial = '' }: { initial?: string } = $props();
	// svelte-ignore state_referenced_locally
	let value = $state(initial);
</script>

<label for="quantity">Quantidade</label>
<DecimalInput
	id="quantity"
	bind:value
	parse={parseQuantity}
	format={formatQuantity}
	explain={quantityError}
/>
<button type="button" onclick={() => (value = '2.000')}>Carregar</button>
<output data-testid="bound">{value}</output>
