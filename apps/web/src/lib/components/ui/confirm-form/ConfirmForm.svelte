<!--
  Botão de uma ação que não tem volta: pergunta antes de enviar. Sem JavaScript, envia direto, e
  por isso os campos vão também no formulário do botão. Só o envio da janela leva `CONFIRMED`: a
  action que não pode errar confere isso e, na falta, pergunta na página. Durante o envio a janela
  não fecha: pareceria uma desistência, e a ação já foi.

  Com `children`, o formulário tem os próprios campos e botões, e o que foi escolhido neles vai junto.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { ActionResult } from '$app/forms';
	import { page } from '$app/state';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import type { ButtonVariant } from '#lib/components/ui/button/variants.js';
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
		confirmVariant = 'danger',
		dismissLabel = 'Cancelar',
		size,
		variant,
		blocked,
		onask,
		focusAfter,
		onresult,
		children
	}: {
		action: `?/${string}`;
		fields?: Record<string, string>;
		/** Texto do botão. Não vale com `children`. */
		label?: string;
		/** Nome completo do botão, quando há vários iguais na tela. Começa com o texto visível. */
		accessibleLabel?: string;
		title: string;
		description: string;
		confirmLabel: string;
		confirmVariant?: ButtonVariant;
		dismissLabel?: string;
		size?: 'sm';
		variant?: ButtonVariant;
		/** O que falta para poder usar o botão. Sem isto, ele funciona. */
		blocked?: string;
		/** Recebe o que foi escolhido nos campos, antes de a janela abrir. */
		onask?: (values: Record<string, string>) => void;
		/** Para onde o foco vai ao fechar, quando há um lugar melhor que o botão. */
		focusAfter?: () => HTMLElement | undefined;
		onresult?: (result: ActionResult) => void;
		children?: Snippet;
	} = $props();

	const blockedId = $props.id();
	let confirming = $state(false);
	let values = $state<Record<string, string>>({});
	let pending = $state(false);

	function ask(event: SubmitEvent & { currentTarget: HTMLFormElement }) {
		event.preventDefault();
		values = {};
		for (const [name, value] of new FormData(event.currentTarget, event.submitter)) {
			if (typeof value === 'string') values[name] = value;
		}
		onask?.(values);
		confirming = true;
	}

	function moveFocus(event: Event) {
		const target = focusAfter?.();
		if (!target) return;
		event.preventDefault();
		target.focus();
	}

	const finish = (result: ActionResult) => {
		confirming = false;
		onresult?.(result);
	};
</script>

<form
	method="POST"
	action={keepQuery(action, page.url)}
	onsubmit={ask}
	class={blocked && 'flex flex-col gap-1.5'}
>
	{#each Object.entries(fields) as [name, value] (name)}
		<input type="hidden" {name} {value} />
	{/each}
	{#if children}
		{@render children()}
	{:else}
		<Button
			type="submit"
			{size}
			{variant}
			class="self-start"
			aria-label={accessibleLabel}
			disabled={Boolean(blocked)}
			aria-describedby={blocked ? blockedId : undefined}
		>
			{label}
		</Button>
		{#if blocked}<p id={blockedId} class="text-xs text-fg-muted">{blocked}</p>{/if}
	{/if}
</form>

<Dialog.Root bind:open={confirming}>
	<Dialog.Content busy={pending} onCloseAutoFocus={moveFocus}>
		<Dialog.Header>
			<Dialog.Title>{title}</Dialog.Title>
			<Dialog.Description>{description}</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button disabled={pending} onclick={() => (confirming = false)}>{dismissLabel}</Button>
			<ActionForm {action} fields={{ ...values, ...CONFIRMED }} bind:pending onresult={finish}>
				<Button type="submit" variant={confirmVariant} loading={pending}>{confirmLabel}</Button>
			</ActionForm>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
