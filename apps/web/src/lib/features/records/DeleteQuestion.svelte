<!-- A pergunta de antes de excluir, para quem usou o botão sem o JavaScript carregado. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { ConfirmQuestion } from '#lib/components/ui/confirm-form/index.js';

	let {
		name,
		warning,
		confirmLabel,
		cancelHref,
		onresult
	}: {
		name: string;
		/** O que se perde ao excluir. */
		warning: string;
		confirmLabel: string;
		/** Endereço já resolvido (resolve() de $app/paths) do cadastro. */
		cancelHref: string;
		onresult: (result: ActionResult) => void;
	} = $props();
</script>

<ConfirmQuestion
	action="?/excluir"
	title="Excluir {name}?"
	description={warning}
	{confirmLabel}
	{cancelHref}
	{onresult}
/>
