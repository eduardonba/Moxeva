<!-- Resposta que vale para o formulário inteiro. Problema de um campo aparece no campo. -->
<script lang="ts">
	import { untrack } from 'svelte';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import type { FormMessage } from '#lib/utils/api-form.js';

	let { message }: { message: FormMessage | undefined } = $props();

	// O envio feito sem JavaScript, ou antes de ele carregar, responde com a página já pronta, e a
	// confirmação só pode aparecer aqui. Nos outros envios ela chega depois, como aviso no canto.
	const fromPage = untrack(() => message);
</script>

{#if message?.kind === 'error'}
	<Alert.Root variant="danger">
		<Alert.Description>{message.text}</Alert.Description>
	</Alert.Root>
{:else if message?.kind === 'success' && message === fromPage}
	<Alert.Root variant="success">
		<Alert.Description>{message.text}</Alert.Description>
	</Alert.Root>
{/if}
