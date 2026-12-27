<!--
  O segundo passo da resposta do cliente: nome, motivo e a confirmação. Funciona sem JavaScript. Não
  usa Superforms nem `bits-ui`, para a página abrir depressa no celular de quem recebe o link.
-->
<script lang="ts" module>
	export const ANSWERS = {
		aprovar: {
			title: 'Aprovar',
			terms:
				'Este é um aceite comercial. Registramos seu nome, a data e o conteúdo aprovado. Não é uma assinatura digital certificada.',
			final: 'A resposta é definitiva.',
			confirm: 'Confirmar aprovação'
		},
		recusar: {
			title: 'Recusar',
			terms: undefined,
			final: 'A resposta é definitiva. A empresa recebe seu nome e o motivo.',
			confirm: 'Confirmar recusa'
		}
	} as const;
</script>

<script lang="ts">
	import { fromAction } from 'svelte/attachments';
	import { enhance, type SubmitFunction } from '$app/forms';
	import { afterNavigate } from '$app/navigation';
	import { page } from '$app/state';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { keepQuery } from '#lib/utils/action.js';
	import { reveal } from '#lib/utils/reveal.js';
	import { UNCONFIRMED, type AnswerRefusal } from './client.js';

	let {
		kind,
		number,
		refusal,
		onanswered
	}: {
		kind: keyof typeof ANSWERS;
		number: number;
		refusal?: AnswerRefusal;
		/** A página já mostra a situação nova. */
		onanswered: () => void;
	} = $props();

	const answer = $derived(ANSWERS[kind]);

	// svelte-ignore state_referenced_locally
	let name = $state(refusal?.name ?? '');
	// svelte-ignore state_referenced_locally
	let note = $state(refusal?.note ?? '');
	let sending = $state(false);
	/** O envio pode ter chegado, e só a resposta dele ter se perdido. */
	let unanswered = $state(false);
	/** Vale até a página trocar: se o link deixar de valer, não dá para dizer que nada foi registrado. */
	let doubt = $state(false);
	const problem = $derived(unanswered ? UNCONFIRMED : refusal?.message);

	const onsubmit: SubmitFunction = ({ cancel }) => {
		if (sending) return cancel();
		sending = true;
		unanswered = false;
		return async ({ result, update }) => {
			const lost =
				(result.type === 'error' && result.status !== 404) ||
				(result.type === 'failure' && result.status >= 500);
			// Só o link que deixou de valer troca de página. Atualizar aqui, com a API fora do ar,
			// trocaria também, e a pessoa ficaria sem o que digitou.
			if (lost) unanswered = doubt = true;
			else {
				// A proposta venceu, ou quem abriu é da empresa: a página mostra a situação nova.
				const changed = result.type === 'failure' && [403, 409].includes(result.status);
				await update({ reset: false, refreshAll: changed });
			}
			sending = false;
			if (!lost && result.type !== 'error') onanswered();
		};
	};

	let form = $state<HTMLFormElement>();
	// Fica depois do documento, e ao abrir pelo botão a página continuaria onde estava.
	afterNavigate(() => form?.scrollIntoView({ block: 'nearest' }));

	const submit = fromAction<HTMLFormElement, SubmitFunction>(enhance, () => onsubmit);
</script>

<form
	bind:this={form}
	method="POST"
	action={keepQuery(`?/${kind}`, page.url)}
	{@attach submit}
	novalidate
	class="flex scroll-my-4 flex-col gap-4 rounded-lg border border-line bg-surface p-5 text-sm sm:p-6"
>
	{#if doubt || refusal?.unconfirmed}<input type="hidden" name="retry" value="1" />{/if}
	<h2 class="text-lg font-semibold">{answer.title} a proposta {number}</h2>
	{#if answer.terms}<p>{answer.terms}</p>{/if}
	<p>{answer.final}</p>
	{#if problem}
		{#key refusal}
			<Alert.Root variant="danger" {@attach reveal}>
				<Alert.Description>{problem}</Alert.Description>
			</Alert.Root>
		{/key}
	{/if}
	<Field label="Seu nome" required error={refusal?.errors?.name}>
		{#snippet children(control)}
			<!-- Quem tocou em "Aprovar" veio para isto. Também leva até aqui sem JavaScript.
			     A margem deixa a confirmação à vista quando o teclado abre. -->
			<Input
				{...control}
				name="name"
				autocomplete="name"
				maxlength={80}
				autofocus
				class="scroll-mb-36"
				bind:value={name}
			/>
		{/snippet}
	</Field>
	{#if kind === 'recusar'}
		<Field label="Motivo (opcional)" error={refusal?.errors?.note}>
			{#snippet children(control)}
				<Textarea {...control} name="note" rows={3} maxlength={1000} bind:value={note} />
			{/snippet}
		</Field>
	{/if}
	<div class="flex flex-wrap gap-3">
		<Button type="submit" variant="primary" loading={sending}>{answer.confirm}</Button>
		<Button href={page.url.pathname} data-sveltekit-noscroll>Voltar</Button>
	</div>
</form>
