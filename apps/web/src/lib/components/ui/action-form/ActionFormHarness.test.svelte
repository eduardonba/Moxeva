<!-- Só para testes: uma lista de opções e um botão dentro do ActionForm. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { Button } from '#lib/components/ui/button/index.js';
	import { ActionForm } from './index.js';

	let { onresult }: { onresult?: (result: ActionResult) => void } = $props();
</script>

<ActionForm action="?/funcao" fields={{ id: 'a1' }} {onresult}>
	{#snippet children(pending)}
		<select name="role" aria-label="Função">
			<option value="owner">Dono</option>
			<option value="viewer">Leitura</option>
		</select>
		<Button type="submit" loading={pending}>Salvar</Button>
	{/snippet}
</ActionForm>
