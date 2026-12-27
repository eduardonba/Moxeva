<!--
  A mesma pergunta do `ConfirmForm`, escrita na página: é o que vê quem usou o botão antes de o
  JavaScript carregar.
-->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import type { ButtonVariant } from '#lib/components/ui/button/variants.js';
	import { CONFIRMED } from '#lib/utils/action.js';

	let {
		action,
		fields = {},
		title,
		description,
		confirmLabel,
		confirmVariant = 'danger',
		dismissLabel = 'Cancelar',
		cancelHref,
		onresult
	}: {
		action: `?/${string}`;
		fields?: Record<string, string>;
		title: string;
		description: string;
		confirmLabel: string;
		confirmVariant?: ButtonVariant;
		dismissLabel?: string;
		/** Endereço já resolvido (resolve() de $app/paths) da página, sem a pergunta. */
		cancelHref: string;
		onresult?: (result: ActionResult) => void;
	} = $props();
</script>

<Alert.Root variant="danger">
	<Alert.Title>{title}</Alert.Title>
	<Alert.Description>{description}</Alert.Description>
	<div class="mt-2 flex flex-wrap gap-3">
		<ActionForm {action} fields={{ ...fields, ...CONFIRMED }} {onresult}>
			{#snippet children(pending)}
				<Button type="submit" variant={confirmVariant} loading={pending}>{confirmLabel}</Button>
			{/snippet}
		</ActionForm>
		<Button href={cancelHref}>{dismissLabel}</Button>
	</div>
</Alert.Root>
