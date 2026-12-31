<!-- Acompanha todo preço: a assinatura é simulada, e ninguém pode achar que vai pagar. -->
<script lang="ts">
	import * as Alert from '#lib/components/ui/alert/index.js';

	let {
		small = false
	}: {
		/** Junto de um botão, sem o destaque do topo da página. */
		small?: boolean;
	} = $props();
</script>

{#snippet text()}Assinatura de demonstração. Nada será cobrado.{/snippet}

{#if small}
	<p class="text-xs text-fg-muted">{@render text()}</p>
{:else}
	<Alert.Root role="note"><Alert.Description>{@render text()}</Alert.Description></Alert.Root>
{/if}
