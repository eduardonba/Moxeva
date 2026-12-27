<!-- Um produto ou serviço. Quem pode mudar edita aqui mesmo; os outros só leem. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { resolve } from '$app/paths';
	import { Breadcrumbs, PageHeader } from '#lib/components/layout/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import { IN_USE_MESSAGE } from '#lib/config/messages.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import CatalogForm from '#lib/features/catalog/CatalogForm.svelte';
	import { KIND_LABEL } from '#lib/features/catalog/item.js';
	import ArchiveActions from '#lib/features/records/ArchiveActions.svelte';
	import DeleteQuestion from '#lib/features/records/DeleteQuestion.svelte';
	import Detail from '#lib/features/records/Detail.svelte';
	import { announce } from '#lib/utils/announce.js';
	import { formatCurrency } from '#lib/utils/format.js';
	import type { PageProps } from './$types';

	let { data, form: result }: PageProps = $props();

	const item = $derived(data.item);
	const slug = $derived(data.tenant.slug);

	const deletion = $derived({
		name: item.name,
		warning: 'Não dá para desfazer. Para só tirar da lista, arquive.',
		confirmLabel: 'Excluir item'
	});
	const itemHref = (id: string) => resolve('/(app)/t/[slug=slug]/catalogo/[id=uuid]', { slug, id });

	let heading = $state<HTMLElement>();
	const onresult = (outcome: ActionResult) => announce(outcome, heading);
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: ${item.name}`)}</title>
</svelte:head>

{#snippet actions()}
	<ArchiveActions
		archived={item.archived}
		blocked={item.in_use ? IN_USE_MESSAGE : undefined}
		{...deletion}
		{onresult}
	/>
{/snippet}

<Breadcrumbs
	items={[
		{ label: 'Catálogo', href: resolve('/(app)/t/[slug=slug]/catalogo', { slug }) },
		{ label: item.name }
	]}
/>
<PageHeader bind:heading title={item.name} actions={data.form ? actions : undefined} />
<FormAlert message={result && 'notice' in result ? result.notice : undefined} />
{#if result && 'confirming' in result}
	<DeleteQuestion {...deletion} cancelHref={itemHref(item.id)} {onresult} />
{/if}
{#if item.archived}<Badge class="self-start">Arquivado</Badge>{/if}

{#if data.form}
	{#key item.id}
		<CatalogForm
			data={data.form}
			action="?/salvar"
			submitLabel="Salvar"
			priceHint="Mudar o preço não altera orçamentos já feitos."
			{itemHref}
		/>
	{/key}
{:else}
	<dl class="grid max-w-3xl gap-4 text-sm sm:grid-cols-2">
		<Detail label="Tipo">{KIND_LABEL[item.kind]}</Detail>
		{#if item.code}<Detail label="Código">{item.code}</Detail>{/if}
		<Detail label="Unidade">{item.unit}</Detail>
		<Detail label="Preço">{formatCurrency(item.unit_price)}</Detail>
		{#if item.description}
			<Detail label="Descrição" class="sm:col-span-2">{item.description}</Detail>
		{/if}
	</dl>
{/if}
