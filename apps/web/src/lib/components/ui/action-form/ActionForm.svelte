<!--
  Formulário de uma ação sem campos para preencher ou validar: um botão, ou uma escolha e um botão.
  Envia uma vez só, mesmo com clique duplo. `children` recebe se o envio está em andamento.
-->
<script lang="ts">
	import { tick, type Snippet } from 'svelte';
	import { fromAction } from 'svelte/attachments';
	import { enhance, type ActionResult, type SubmitFunction } from '$app/forms';
	import { page } from '$app/state';
	import { keepQuery } from '#lib/utils/action.js';

	let {
		action,
		fields = {},
		class: className,
		pending = $bindable(false),
		onresult,
		children
	}: {
		/** Nome da action, como `?/remover`. O resto do endereço da página é mantido. */
		action: `?/${string}`;
		fields?: Record<string, string>;
		class?: string;
		/** Se o envio está em andamento, para quem está em volta do formulário. */
		pending?: boolean;
		onresult?: (result: ActionResult) => void;
		children: Snippet<[pending: boolean]>;
	} = $props();

	const onsubmit: SubmitFunction = ({ cancel, submitter }) => {
		if (pending) return cancel();
		pending = true;
		return async ({ result, update }) => {
			// Limpar voltaria uma lista de opções para a primeira delas. Uma recusa também atualiza a
			// página: o mais provável é que ela esteja velha.
			await update({ reset: false, refreshAll: result.type !== 'error' });
			pending = false;
			await tick();
			// O botão perdeu o foco enquanto esperava. Se ele ainda existe, o foco volta, sem rolar: numa
			// recusa, a tela acabou de ir até o motivo dela.
			if (document.activeElement === document.body) submitter?.focus({ preventScroll: true });
			onresult?.(result);
		};
	};
	const submit = fromAction<HTMLFormElement, SubmitFunction>(enhance, () => onsubmit);
</script>

<form method="POST" action={keepQuery(action, page.url)} class={className} {@attach submit}>
	{#each Object.entries(fields) as [name, value] (name)}
		<input type="hidden" {name} {value} />
	{/each}
	{@render children(pending)}
</form>
