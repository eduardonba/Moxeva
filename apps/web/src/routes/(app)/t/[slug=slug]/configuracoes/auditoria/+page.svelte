<!-- Auditoria: o que foi feito na empresa. Só Dono e Administrador. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { Breadcrumbs, PageHeader } from '#lib/components/layout/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import AuditFilters from '#lib/features/audit/AuditFilters.svelte';
	import AuditList from '#lib/features/audit/AuditList.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const slug = $derived(data.tenant.slug);
	const address = $derived(resolve('/(app)/t/[slug=slug]/configuracoes/auditoria', { slug }));
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: auditoria`)}</title>
</svelte:head>

<Breadcrumbs
	items={[
		{ label: 'Configurações', href: resolve('/(app)/t/[slug=slug]/configuracoes', { slug }) },
		{ label: 'Auditoria' }
	]}
/>

<PageHeader
	title="Auditoria"
	description="O que foi feito na empresa no último ano. As respostas que os clientes dão pelo link ficam no histórico de cada proposta."
/>

<AuditFilters
	{address}
	people={data.audit?.people ?? []}
	query={data.query}
	error={data.dateError}
/>

{#if data.audit}
	<AuditList audit={data.audit} query={data.query} {address} {slug} />
{/if}
