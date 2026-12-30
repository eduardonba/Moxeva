<!-- A proposta que o cliente recebe pelo link: ler e responder, sem conta e sem JavaScript. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import ClientAnswer from '#lib/features/proposals/ClientAnswer.svelte';
	import { describePublicAnswer } from '#lib/features/proposals/client.js';
	import { countView } from '#lib/features/proposals/count-view.js';
	import ProposalDocument from '#lib/features/proposals/ProposalDocument.svelte';
	import { formatDay } from '#lib/utils/format.js';
	import type { PageProps } from './$types';

	let { data, params, form: refusal }: PageProps = $props();

	const proposal = $derived(data.proposal);
	const title = $derived(`Proposta de ${proposal.company}`);
	const canAnswer = $derived(proposal.state === 'sent' && !proposal.viewing_as_member);
	const asked = $derived(page.url.searchParams.get('resposta'));
	const answering = $derived(asked === 'aprovar' || asked === 'recusar' ? asked : undefined);

	onMount(() => (canAnswer ? countView(params.token) : undefined));

	let outcome = $state<HTMLElement>();
</script>

<!-- A prévia que os aplicativos de mensagem mostram só diz de quem é. Nada de número, cliente ou
     valores, e nada de `og:url`, que traria o link. -->
<svelte:head>
	<title>{title}</title>
	<meta name="robots" content="noindex, nofollow" />
	<meta property="og:title" content={title} />
	<meta property="og:description" content="Abra para ver a proposta." />
</svelte:head>

<main
	class="mx-auto flex min-h-dvh max-w-3xl flex-col gap-4 px-4 pt-4 sm:pt-8 {canAnswer && !answering
		? ''
		: 'pb-8'}"
>
	{#if proposal.viewing_as_member}
		<Alert.Root variant="info">
			<Alert.Description>
				Você está vendo como o cliente. Sua visita não conta, e a resposta só pode ser dada por ele.
			</Alert.Description>
		</Alert.Root>
	{/if}

	{#if proposal.document}
		{#snippet banner()}
			<p bind:this={outcome} tabindex="-1" class="font-medium wrap-anywhere">
				{#if proposal.answer}
					{describePublicAnswer(proposal.answer, proposal.company)}
				{:else}
					Vale até {formatDay(proposal.valid_until)}, às 23h59 (horário de São Paulo).
				{/if}
			</p>
		{/snippet}
		<!-- No alto, longe de Aprovar e Recusar. `reload`: é um arquivo, e não uma página do site. -->
		<Button href="{page.url.pathname}/pdf" class="self-end" data-sveltekit-reload>
			Baixar PDF
		</Button>
		<ProposalDocument
			document={proposal.document}
			level={1}
			logo={proposal.logo ? `${page.url.pathname}/logo` : undefined}
			{banner}
		/>
	{:else}
		<div bind:this={outcome} tabindex="-1" class="flex flex-col gap-3 py-8">
			{#if refusal?.late}
				<Alert.Root variant="warning">
					<Alert.Description>
						O prazo acabou antes da sua resposta. Nada foi registrado.
					</Alert.Description>
				</Alert.Root>
			{/if}
			<h1 class="text-2xl font-semibold wrap-anywhere">
				Proposta {proposal.number} de {proposal.company}
			</h1>
			<p>Esta proposta venceu em {formatDay(proposal.valid_until)}.</p>
			<p>Peça uma nova para {proposal.company}.</p>
		</div>
	{/if}

	{#if canAnswer && answering}
		{#key answering}
			<ClientAnswer
				kind={answering}
				number={proposal.number}
				refusal={refusal ?? undefined}
				onanswered={() => {
					if (!canAnswer) outcome?.focus();
				}}
			/>
		{/key}
	{:else if canAnswer}
		<!-- Presos embaixo, mas ainda no fluxo: no fim da página, ficam depois do documento. -->
		<nav
			aria-label="Responder"
			class="sticky bottom-0 -mx-4 mt-auto flex gap-3 border-t border-line bg-bg px-4 pt-3 pb-[calc(0.75rem+env(safe-area-inset-bottom))]"
		>
			<Button
				href="{page.url.pathname}?resposta=aprovar"
				variant="primary"
				class="h-11 grow"
				data-sveltekit-noscroll
			>
				Aprovar
			</Button>
			<Button href="{page.url.pathname}?resposta=recusar" class="h-11 grow" data-sveltekit-noscroll>
				Recusar
			</Button>
		</nav>
	{/if}
</main>
