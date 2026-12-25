<script lang="ts">
	import AddressBook from 'phosphor-svelte/lib/AddressBook';
	import { resolve } from '$app/paths';
	import { PageHeader } from '#lib/components/layout/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import CustomerTable from '#lib/features/customers/CustomerTable.svelte';
	import { KIND_OPTIONS } from '#lib/features/customers/customer.js';
	import ListFilters from '#lib/features/records/ListFilters.svelte';
	import RecordList from '#lib/features/records/RecordList.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const slug = $derived(data.tenant.slug);
	const canWrite = $derived(data.tenant.permissions.includes('customers.write'));
	const address = $derived(resolve('/(app)/t/[slug=slug]/clientes', { slug }));
	const href = (id: string) => resolve('/(app)/t/[slug=slug]/clientes/[id=uuid]', { slug, id });
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: clientes`)}</title>
</svelte:head>

{#snippet create(label: string)}
	<Button variant="primary" href={resolve('/(app)/t/[slug=slug]/clientes/novo', { slug })}>
		{label}
	</Button>
{/snippet}
{#snippet add()}{@render create('Novo cliente')}{/snippet}
{#snippet addFirst()}{@render create('Cadastrar cliente')}{/snippet}

<PageHeader title="Clientes" actions={canWrite ? add : undefined} />

<FormAlert message={data.deleted ? { kind: 'success', text: 'Cliente excluído' } : undefined} />

<ListFilters
	{address}
	label="Buscar"
	placeholder="Nome, documento, e-mail ou telefone"
	kinds={KIND_OPTIONS}
	query={data.query}
/>

<RecordList
	records={data.customers}
	query={data.query}
	{address}
	noun={{ one: 'cliente', many: 'clientes' }}
	empty={{
		icon: AddressBook,
		title: 'Nenhum cliente ainda',
		description: 'Os clientes cadastrados aparecem aqui, em ordem alfabética.',
		action: canWrite ? addFirst : undefined
	}}
>
	{#snippet children(customers)}
		<CustomerTable {customers} {href} />
	{/snippet}
</RecordList>
