<!--
  Botão de uma ação que não tem volta: pergunta antes de enviar. Sem JavaScript, envia direto, e
  por isso os campos vão também no formulário do botão. Só o envio da janela leva `CONFIRMED`: a
  action que não pode errar confere isso e, na falta, pergunta na página. Durante o envio a janela
  não fecha: pareceria uma desistência, e a ação já foi.
-->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { page } from '$app/state';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { CONFIRMED, keepQuery } from '#lib/utils/action.js';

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
	let pending = $state(false);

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
	<Dialog.Content busy={pending}>
		<Dialog.Header>
			<Dialog.Title>{title}</Dialog.Title>
			<Dialog.Description>{description}</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button disabled={pending} onclick={() => (confirming = false)}>{dismissLabel}</Button>
			<ActionForm {action} fields={{ ...fields, ...CONFIRMED }} bind:pending onresult={finish}>
				<Button type="submit" variant="danger" loading={pending}>{confirmLabel}</Button>
			</ActionForm>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
