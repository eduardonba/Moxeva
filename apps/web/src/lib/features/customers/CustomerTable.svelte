<!-- Clientes de uma página da lista. No celular, documento e contato vão embaixo do nome. -->
<script lang="ts">
	import type { components } from '#lib/api/schema.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import { formatDocument } from '#lib/utils/document.js';

	let {
		customers,
		href
	}: {
		customers: components['schemas']['CustomerSummary'][];
		/** Endereço já resolvido (resolve() de $app/paths) de um cliente. */
		href: (id: string) => string;
	} = $props();

	const rows = $derived(
		customers.map(({ id, name, document, email, phone }) => ({
			id,
			name,
			document: document && formatDocument(document),
			contacts: [email, phone].filter((contact) => contact !== null)
		}))
	);
</script>

<Table.Root class="table-fixed">
	<Table.Caption class="sr-only">Clientes</Table.Caption>
	<Table.Header>
		<Table.Row>
			<Table.Head>Nome</Table.Head>
			<Table.Head class="w-44 max-sm:hidden">CPF ou CNPJ</Table.Head>
			<Table.Head class="max-sm:hidden">Contato</Table.Head>
		</Table.Row>
	</Table.Header>
	<Table.Body>
		{#each rows as { id, name, document, contacts } (id)}
			<Table.Row>
				<Table.Cell>
					<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
					<a href={href(id)} title={name} class="block truncate font-medium hover:underline">
						{name}
					</a>
					<!-- Pela posição: o mesmo texto digitado em dois campos repetiria a chave. -->
					{#each [document, contacts[0]].filter(Boolean) as line, position (position)}
						<p class="truncate text-fg-muted sm:hidden">{line}</p>
					{/each}
				</Table.Cell>
				<Table.Cell class="whitespace-nowrap tabular-nums max-sm:hidden">{document}</Table.Cell>
				<Table.Cell class="max-sm:hidden">
					{#each contacts as contact, position (position)}
						<p class="truncate" title={contact}>{contact}</p>
					{/each}
				</Table.Cell>
			</Table.Row>
		{/each}
	</Table.Body>
</Table.Root>
