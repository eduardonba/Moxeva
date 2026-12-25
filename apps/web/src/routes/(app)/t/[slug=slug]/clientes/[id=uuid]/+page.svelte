<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { resolve } from '$app/paths';
	import { Breadcrumbs, PageHeader } from '#lib/components/layout/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import ContactLinks from '#lib/features/customers/ContactLinks.svelte';
	import ContactList from '#lib/features/customers/ContactList.svelte';
	import { addressLines, DOCUMENT_LABEL, KIND_LABEL } from '#lib/features/customers/customer.js';
	import ArchiveActions from '#lib/features/records/ArchiveActions.svelte';
	import DeleteQuestion from '#lib/features/records/DeleteQuestion.svelte';
	import Detail from '#lib/features/records/Detail.svelte';
	import { announce } from '#lib/utils/announce.js';
	import { formatDocument } from '#lib/utils/document.js';
	import type { PageProps } from './$types';

	let { data, form: result }: PageProps = $props();

	const customer = $derived(data.customer);
	const slug = $derived(data.tenant.slug);
	const canWrite = $derived(data.tenant.permissions.includes('customers.write'));
	const lines = $derived(customer.address ? addressLines(customer.address) : []);
	const answer = $derived(result && 'notice' in result ? result : undefined);

	const deletion = $derived({
		name: customer.name,
		warning: 'Os contatos vão junto, e não dá para desfazer. Para só tirar da lista, arquive.',
		confirmLabel: 'Excluir cliente'
	});

	let heading = $state<HTMLElement>();
	let contacts = $state<HTMLElement>();

	const onresult = (outcome: ActionResult) => announce(outcome, heading);
	/** Quem foi removido leva o botão junto, e o foco precisa ir para um lugar que existe. */
	const onContactResult = (outcome: ActionResult) => announce(outcome, contacts);
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: ${customer.name}`)}</title>
</svelte:head>

{#snippet actions()}
	<Button
		href={resolve('/(app)/t/[slug=slug]/clientes/[id=uuid]/editar', { slug, id: customer.id })}
	>
		Editar
	</Button>
	<ArchiveActions archived={customer.archived} {...deletion} {onresult} />
{/snippet}

<Breadcrumbs
	items={[
		{ label: 'Clientes', href: resolve('/(app)/t/[slug=slug]/clientes', { slug }) },
		{ label: customer.name }
	]}
/>
<PageHeader bind:heading title={customer.name} actions={canWrite ? actions : undefined} />
<FormAlert message={answer?.place === 'cliente' ? answer.notice : undefined} />
{#if result && 'confirming' in result}
	<DeleteQuestion
		{...deletion}
		cancelHref={resolve('/(app)/t/[slug=slug]/clientes/[id=uuid]', { slug, id: customer.id })}
		{onresult}
	/>
{/if}

<div class="flex flex-col gap-4">
	{#if customer.archived}<Badge class="self-start">Arquivado</Badge>{/if}
	<dl class="grid max-w-3xl gap-4 text-sm sm:grid-cols-2">
		<Detail label="Tipo">{KIND_LABEL[customer.kind]}</Detail>
		{#if customer.document}
			<Detail label={DOCUMENT_LABEL[customer.kind]}>{formatDocument(customer.document)}</Detail>
		{/if}
		{#if customer.email}
			<Detail label="E-mail"><ContactLinks email={customer.email} phone={null} /></Detail>
		{/if}
		{#if customer.phone}
			<Detail label="Telefone"><ContactLinks email={null} phone={customer.phone} /></Detail>
		{/if}
		{#if lines.length}
			<Detail label="Endereço">{lines.join('\n')}</Detail>
		{/if}
		{#if customer.notes}
			<Detail label="Observações" class="sm:col-span-2">{customer.notes}</Detail>
		{/if}
	</dl>
</div>

<section aria-labelledby="contatos" class="flex max-w-3xl flex-col gap-4">
	<h2 id="contatos" tabindex="-1" bind:this={contacts} class="font-semibold">Contatos</h2>
	<FormAlert message={answer?.place === 'contatos' ? answer.notice : undefined} />
	<!-- O que foi digitado para um cliente não passa para o outro. -->
	{#key customer.id}
		<ContactList
			contacts={customer.contacts}
			forms={data.contactForms}
			newForm={data.newContact}
			{canWrite}
			onresult={onContactResult}
		/>
	{/key}
</section>
