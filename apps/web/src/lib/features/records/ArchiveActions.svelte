<!-- Arquivar ou desarquivar, e excluir, um cadastro aberto. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { ConfirmForm } from '#lib/components/ui/confirm-form/index.js';

	let {
		archived,
		name,
		warning,
		confirmLabel,
		onresult
	}: {
		archived: boolean;
		name: string;
		/** O que se perde ao excluir. */
		warning: string;
		confirmLabel: string;
		onresult: (result: ActionResult) => void;
	} = $props();
</script>

<!-- Um formulário só para os dois sentidos: o botão continua na página, e o foco também. -->
<ActionForm action={archived ? '?/desarquivar' : '?/arquivar'} {onresult}>
	{#snippet children(pending)}
		<Button type="submit" loading={pending}>{archived ? 'Desarquivar' : 'Arquivar'}</Button>
	{/snippet}
</ActionForm>
<ConfirmForm
	action="?/excluir"
	label="Excluir"
	title="Excluir {name}?"
	description={warning}
	{confirmLabel}
	{onresult}
/>
