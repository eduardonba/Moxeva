<!-- A pergunta de antes de excluir, para quem usou o botão sem o JavaScript carregado. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { CONFIRMED } from '#lib/utils/action.js';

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

<Alert.Root variant="danger">
	<Alert.Title>Excluir {name}?</Alert.Title>
	<Alert.Description>{warning}</Alert.Description>
	<div class="mt-2 flex flex-wrap gap-3">
		<ActionForm action="?/excluir" fields={CONFIRMED} {onresult}>
			{#snippet children(pending)}
				<Button type="submit" variant="danger" loading={pending}>{confirmLabel}</Button>
			{/snippet}
		</ActionForm>
		<Button href={cancelHref}>Cancelar</Button>
	</div>
</Alert.Root>
