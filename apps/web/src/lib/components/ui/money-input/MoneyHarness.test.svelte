<!-- Só para testes: MoneyInput num formulário, com valor vinculado e troca vinda de fora. -->
<script lang="ts">
	import { MoneyInput } from './index.js';

	let {
		initial = null,
		onsend
	}: { initial?: string | null; onsend?: (price: FormDataEntryValue | null) => void } = $props();
	// svelte-ignore state_referenced_locally
	let value = $state<string | null>(initial);
	let invalid = $state(false);

	function submit(event: SubmitEvent & { currentTarget: HTMLFormElement }) {
		event.preventDefault();
		onsend?.(new FormData(event.currentTarget).get('price'));
	}
</script>

<form onsubmit={submit}>
	<label for="price">Preço</label>
	<MoneyInput id="price" name="price" bind:value bind:invalid />
	<button>Salvar</button>
</form>
<button type="button" onclick={() => (value = '2500.00')}>Carregar</button>
<button type="button" onclick={() => (value = null)}>Limpar</button>
<output data-testid="bound">{value === null ? 'null' : value}</output>
<output data-testid="invalid">{invalid}</output>
