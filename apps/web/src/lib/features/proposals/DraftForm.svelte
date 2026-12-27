<!-- Textos e validade do rascunho. Os itens e os valores são os do orçamento. -->
<script lang="ts">
	import { untrack } from 'svelte';
	import type { SuperValidated } from 'sveltekit-superforms';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { isPast } from '#lib/features/budgets/budget.js';
	import RecordAlert from '#lib/features/records/RecordAlert.svelte';
	import { proposalSchema, type ProposalData } from '#lib/schemas/proposal.js';
	import { apiForm, type FormMessage } from '#lib/utils/api-form.js';
	import { toProposalForm, type ProposalDetails } from './proposal.js';

	let {
		data,
		proposal,
		dateError,
		dirty = $bindable(false)
	}: {
		data: SuperValidated<ProposalData, FormMessage>;
		/** O que está salvo. */
		proposal: ProposalDetails;
		/** Por que a validade salva impediu o envio. */
		dateError?: string;
		dirty?: boolean;
	} = $props();

	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data, proposalSchema, {
		keepOnReload: true
	});

	const same = (a: ProposalData, b: ProposalData) =>
		a.title === b.title &&
		a.intro === b.intro &&
		a.terms === b.terms &&
		a.valid_until === b.valid_until;
	const saved = $derived(toProposalForm(proposal));
	const changed = $derived(!same($form, saved));
	$effect(() => {
		dirty = changed;
	});

	// A página carrega de novo depois de um envio recusado. Quem não mexeu em nada passa a ver o que
	// está salvo agora; o que foi digitado fica.
	let basis = untrack(() => saved);
	$effect(() => {
		const next = saved;
		untrack(() => {
			if (same($form, basis)) $form = next;
			basis = next;
		});
	});

	const dateHint = $derived(
		!$form.valid_until
			? 'Diga até quando a proposta vale antes de gerar o link.'
			: isPast($form.valid_until, Date.now())
				? 'Esta data já passou. Troque antes de gerar o link.'
				: undefined
	);
	const refusedDate = $derived($form.valid_until === saved.valid_until ? dateError : undefined);
</script>

<form
	method="POST"
	action="?/salvar"
	{@attach enhance}
	novalidate
	autocomplete="off"
	class="flex flex-col gap-4"
>
	<RecordAlert message={$message} subject="esta proposta" href={() => ''} />
	<input type="hidden" name="revision" value={$form.revision} />
	<div class="grid gap-4 sm:grid-cols-6">
		<div class="min-w-0 sm:col-span-4">
			<Field label="Título" required error={$errors.title?.[0]}>
				{#snippet children(control)}
					<Input {...control} name="title" bind:value={$form.title} />
				{/snippet}
			</Field>
		</div>
		<div class="min-w-0 sm:col-span-2">
			<Field
				label="Validade"
				description={refusedDate ? undefined : dateHint}
				error={$errors.valid_until?.[0] ?? refusedDate}
			>
				{#snippet children(control)}
					<Input {...control} type="date" name="valid_until" bind:value={$form.valid_until} />
				{/snippet}
			</Field>
		</div>
	</div>
	<Field label="Apresentação" error={$errors.intro?.[0]}>
		{#snippet children(control)}
			<Textarea {...control} name="intro" rows={4} bind:value={$form.intro} />
		{/snippet}
	</Field>
	<Field
		label="Condições"
		description="Forma de pagamento, prazo e o que mais foi combinado."
		error={$errors.terms?.[0]}
	>
		{#snippet children(control)}
			<Textarea {...control} name="terms" rows={6} bind:value={$form.terms} />
		{/snippet}
	</Field>
	<Button type="submit" class="self-start" loading={$submitting}>Salvar</Button>
</form>
