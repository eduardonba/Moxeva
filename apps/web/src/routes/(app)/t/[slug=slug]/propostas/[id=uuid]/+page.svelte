<!-- Uma versão da proposta: o rascunho para editar e enviar, ou o que foi enviado, para acompanhar. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { resolve } from '$app/paths';
	import { Breadcrumbs, PageHeader } from '#lib/components/layout/index.js';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { ConfirmForm, ConfirmQuestion } from '#lib/components/ui/confirm-form/index.js';
	import { StatusPill } from '#lib/components/ui/status-pill/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import PlanNotice from '#lib/features/billing/PlanNotice.svelte';
	import AnswerForm from '#lib/features/proposals/AnswerForm.svelte';
	import DraftForm from '#lib/features/proposals/DraftForm.svelte';
	import LinkPanel from '#lib/features/proposals/LinkPanel.svelte';
	import { describeAnswer, momentOf } from '#lib/features/proposals/proposal.js';
	import ProposalDocument from '#lib/features/proposals/ProposalDocument.svelte';
	import ProposalTimeline from '#lib/features/proposals/ProposalTimeline.svelte';
	import {
		answerQuestion,
		CANCEL,
		DELETE_DRAFT,
		REPLACE_LINK,
		sendQuestion
	} from '#lib/features/proposals/questions.js';
	import SendProposal from '#lib/features/proposals/SendProposal.svelte';
	import { logoUrl } from '#lib/features/tenants/logo.js';
	import { announce } from '#lib/utils/announce.js';
	import { reveal } from '#lib/utils/reveal.js';
	import type { PageProps } from './$types';

	let { data, form: result }: PageProps = $props();

	const proposal = $derived(data.proposal);
	const slug = $derived(data.tenant.slug);
	const canWrite = $derived(data.tenant.permissions.includes('proposals.write'));
	const open = $derived(proposal.state === 'sent' || proposal.state === 'viewed');
	const hrefOf = (id: string) => resolve('/(app)/t/[slug=slug]/propostas/[id=uuid]', { slug, id });
	const budgetHref = $derived(
		resolve('/(app)/t/[slug=slug]/orcamentos/[id=uuid]', { slug, id: proposal.budget_id })
	);
	const customerHref = $derived(
		resolve('/(app)/t/[slug=slug]/clientes/[id=uuid]', { slug, id: proposal.customer.id })
	);

	const refused = $derived(result && 'refused' in result ? result.refused : undefined);
	const answered = $derived(result && 'notice' in result ? result : undefined);
	const question = $derived.by(() => {
		if (!result || !('confirming' in result) || !result.confirming) return undefined;
		if (result.confirming === 'responder') return result.typed && answerQuestion(result.typed);
		if ('seen' in result) {
			// Sem JavaScript, a página não sabe se o rascunho tem mudanças por salvar.
			const { description, ...rest } = sendQuestion(proposal, result.seen);
			const unsaved = 'O que você digitou no rascunho e não salvou não vai na proposta.';
			return { ...rest, description: `${description} ${unsaved}` };
		}
		return {
			enviar: sendQuestion(proposal),
			excluir: DELETE_DRAFT,
			'trocar-link': REPLACE_LINK,
			cancelar: CANCEL
		}[result.confirming];
	});

	let dirty = $state(false);
	let heading = $state<HTMLElement>();
	let refusal = $state<HTMLElement>();
	const onresult = (outcome: ActionResult) => announce(outcome, heading);
	/** O aviso do link fica na página, junto dele: repetir no canto da tela seria demais. */
	const onlink = () => {
		if (document.activeElement === document.body) heading?.focus();
	};
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: proposta ${proposal.number}`)}</title>
</svelte:head>

{#snippet actions()}
	{#if proposal.state === 'draft'}
		<ConfirmForm {...DELETE_DRAFT} label="Excluir" {onresult} />
	{:else if open}
		<ConfirmForm {...CANCEL} label="Cancelar proposta" {onresult} />
	{:else if data.next?.draft}
		<Button href={hrefOf(data.next.draft)}>Abrir rascunho</Button>
	{:else if data.next && !proposal.budget_archived}
		<ActionForm action="?/nova-versao" fields={{ id: proposal.budget_id }} {onresult}>
			{#snippet children(pending)}
				<Button type="submit" loading={pending}>Criar nova versão</Button>
			{/snippet}
		</ActionForm>
	{/if}
{/snippet}

<Breadcrumbs
	items={[
		{ label: 'Propostas', href: resolve('/(app)/t/[slug=slug]/propostas', { slug }) },
		{ label: `Nº ${proposal.number}` }
	]}
/>
<PageHeader
	bind:heading
	title="Proposta {proposal.number}{proposal.version > 1 ? `, versão ${proposal.version}` : ''}"
	actions={canWrite ? actions : undefined}
/>
<FormAlert message={answered?.place === 'proposta' ? answered.notice : undefined} />
{#if refused}
	{#key refused}
		<!-- Recebe o foco: quem confirmou estava na janela, que acabou de fechar. -->
		<div bind:this={refusal} tabindex="-1" class="scroll-m-4" {@attach reveal}>
			<Alert.Root variant="danger">
				<Alert.Description>{refused.text}</Alert.Description>
				<!-- eslint-disable svelte/no-navigation-without-resolve -- já vêm resolvidos -->
				{#if refused.items}
					<a href={budgetHref} class="font-medium underline underline-offset-2">
						Abrir o orçamento
					</a>
				{:else if refused.approved}
					<a href={hrefOf(refused.approved)} class="font-medium underline underline-offset-2">
						Abrir a versão aprovada
					</a>
				{/if}
				<!-- eslint-enable svelte/no-navigation-without-resolve -->
			</Alert.Root>
		</div>
	{/key}
{/if}
{#if question}
	<ConfirmQuestion {...question} cancelHref={hrefOf(proposal.id)} {onresult} />
{/if}

<div class="flex flex-col gap-2 text-sm">
	<div class="flex flex-wrap items-center gap-3">
		<StatusPill status={proposal.state} />
		{#if proposal.budget_archived}<Badge>Orçamento arquivado</Badge>{/if}
	</div>
	<!-- eslint-disable svelte/no-navigation-without-resolve -- já vêm resolvidos -->
	<p class="wrap-anywhere text-fg-muted">
		Para <a href={customerHref} class="underline underline-offset-2">{proposal.customer.name}</a>,
		{proposal.state === 'draft' ? 'com os itens do' : 'feita do'}
		<a href={budgetHref} class="underline underline-offset-2">orçamento {proposal.number}</a>.
	</p>
	<!-- eslint-enable svelte/no-navigation-without-resolve -->
	{#if proposal.last_viewed_at}
		<p class="text-fg-muted">
			O cliente abriu pela última vez em {momentOf(proposal.last_viewed_at)}.
		</p>
	{/if}
</div>

{#if proposal.answer}
	<div class="flex max-w-3xl flex-col gap-1 rounded-md border border-line p-4 text-sm">
		<p class="wrap-anywhere">{describeAnswer(proposal.answer)}</p>
		{#if proposal.answer.note}
			<p class="wrap-anywhere whitespace-pre-line text-fg-muted">{proposal.answer.note}</p>
		{/if}
	</div>
{/if}

{#if data.link}
	<LinkPanel
		link={data.link}
		notice={answered?.place === 'link' ? answered.notice : undefined}
		onresult={onlink}
	/>
{/if}

{#if data.form}
	<div class="flex max-w-3xl flex-col gap-6">
		<PlanNotice text={data.planNotice} {slug} />
		{#key proposal.id}
			<DraftForm data={data.form} {proposal} dateError={refused?.date} bind:dirty />
		{/key}
		<SendProposal
			{proposal}
			{dirty}
			focusAfter={() => (refused ? refusal : undefined)}
			onresult={onlink}
		/>
	</div>
{/if}

<section aria-labelledby="folha" class="flex max-w-3xl flex-col gap-3">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<h2 id="folha" class="font-semibold">
			{proposal.state === 'draft' ? 'Como o cliente vai ver' : 'O que foi enviado'}
		</h2>
		{#if proposal.state !== 'draft'}
			<!-- `reload`: é um arquivo, e não uma página do site. -->
			<Button href="{hrefOf(proposal.id)}/pdf" data-sveltekit-reload>Baixar PDF</Button>
		{/if}
	</div>
	<ProposalDocument document={proposal.document} level={3} logo={logoUrl(data.tenant)} />
</section>

{#if canWrite && open}<AnswerForm {onresult} />{/if}

<ProposalTimeline events={proposal.events} answer={proposal.answer} />
