<!--
  Botão de uma ação que não tem volta: pergunta antes de enviar. Sem JavaScript, envia direto, e
  por isso os campos vão também no formulário do botão.
-->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { page } from '$app/state';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { keepQuery } from '#lib/utils/action.js';

	let {
		action,
		fields = {},
		label,
		accessibleLabel,
		title,
		description,
		confirmLabel,
		dismissLabel = 'Cancelar',
		size,
		variant,
		onresult
	}: {
		action: `?/${string}`;
		fields?: Record<string, string>;
		label: string;
		/** Nome completo do botão, quando há vários iguais na tela. Começa com o texto visível. */
		accessibleLabel?: string;
		title: string;
		description: string;
		confirmLabel: string;
		dismissLabel?: string;
		size?: 'sm';
		variant?: 'ghost';
		onresult?: (result: ActionResult) => void;
	} = $props();

	let confirming = $state(false);

	const finish = (result: ActionResult) => {
		confirming = false;
		onresult?.(result);
	};
</script>

<form
	method="POST"
	action={keepQuery(action, page.url)}
	onsubmit={(event) => {
		event.preventDefault();
		confirming = true;
	}}
>
	{#each Object.entries(fields) as [name, value] (name)}
		<input type="hidden" {name} {value} />
	{/each}
	<Button type="submit" {size} {variant} aria-label={accessibleLabel}>{label}</Button>
</form>

<Dialog.Root bind:open={confirming}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>{title}</Dialog.Title>
			<Dialog.Description>{description}</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button onclick={() => (confirming = false)}>{dismissLabel}</Button>
			<ActionForm {action} {fields} onresult={finish}>
				{#snippet children(pending)}
					<Button type="submit" variant="danger" loading={pending}>{confirmLabel}</Button>
				{/snippet}
			</ActionForm>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
