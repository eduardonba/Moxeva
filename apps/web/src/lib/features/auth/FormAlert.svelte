<!-- Resposta que vale para o formulário inteiro. Problema de um campo aparece no campo. -->
<script lang="ts">
	import { untrack } from 'svelte';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import type { FormMessage } from '#lib/utils/api-form.js';

	let { message }: { message: FormMessage | undefined } = $props();

	// O envio feito sem JavaScript, ou antes de ele carregar, responde com a página já pronta, e a
	// confirmação só pode aparecer aqui. Nos outros envios ela chega depois, como aviso no canto.
	const fromPage = untrack(() => message);

	/** O botão pode estar longe daqui, e uma recusa que ninguém vê parece sucesso. */
	const reveal = (alert: HTMLElement) => alert.scrollIntoView({ block: 'nearest' });
</script>

{#if message?.kind === 'error'}
	<!-- Uma recusa nova com o mesmo texto também precisa ser vista e lida em voz alta. -->
	{#key message}
		<Alert.Root variant="danger" class="scroll-m-4" {@attach reveal}>
			<Alert.Description>{message.text}</Alert.Description>
		</Alert.Root>
	{/key}
{:else if message?.kind === 'success' && message === fromPage}
	<Alert.Root variant="success">
		<Alert.Description>{message.text}</Alert.Description>
	</Alert.Root>
{/if}
