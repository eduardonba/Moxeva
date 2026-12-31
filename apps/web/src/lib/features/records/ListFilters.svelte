<!--
  Busca e filtros de uma lista de cadastros. É um formulário GET: funciona sem JavaScript, o
  endereço da página guarda o que foi escolhido, e uma busca nova começa da primeira página.
-->
<script lang="ts">
	import { buttonVariants } from '#lib/components/ui/button/variants.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { NativeSelect } from '#lib/components/ui/native-select/index.js';
	import { clearedHref, type ListFilter } from './list-query.js';

	let {
		address,
		label,
		placeholder,
		kinds,
		kindLabel = 'Tipo',
		states,
		archivable = true,
		query
	}: {
		/** Endereço da lista, já resolvido (resolve() de $app/paths). */
		address: string;
		label: string;
		placeholder: string;
		/** Sem isto, a lista não tem tipos. */
		kinds?: readonly { value: string; label: string }[];
		kindLabel?: string;
		/** Situações da proposta. Sem isto, a lista não tem situações. */
		states?: readonly { value: string; label: string }[];
		/** Se a lista separa os arquivados. */
		archivable?: boolean;
		/** O que está aplicado. */
		query: ListFilter;
	} = $props();

	// Os campos só voltam ao que está aplicado quando isso muda: a página pode carregar de novo no
	// meio da digitação.
	const appliedQ = $derived(query.q);
	const appliedKind = $derived(query.kind ?? '');
	const appliedState = $derived(query.state ?? '');
	const appliedArchived = $derived(query.archived ? '1' : '');
	let q = $derived(appliedQ);
	let kind = $derived(appliedKind);
	let state = $derived(appliedState);
	let archived = $derived(appliedArchived);

	const filtered = $derived(Boolean(appliedQ || appliedKind || appliedState || appliedArchived));

	function clear() {
		q = '';
		kind = '';
		state = '';
		archived = '';
	}

	const apply = (event: Event & { currentTarget: HTMLSelectElement }) =>
		event.currentTarget.form?.requestSubmit();
</script>

<form
	method="GET"
	action={address}
	role="search"
	data-sveltekit-reset="false"
	class="flex flex-wrap items-end gap-3"
>
	<div class="min-w-0 grow basis-full sm:basis-64">
		<Field {label}>
			{#snippet children(control)}
				<Input
					{...control}
					type="search"
					name="busca"
					maxlength={120}
					autocomplete="off"
					{placeholder}
					bind:value={q}
				/>
			{/snippet}
		</Field>
	</div>
	{#if kinds}
		<div class="grow sm:w-36 sm:grow-0">
			<Field label={kindLabel}>
				{#snippet children(control)}
					<NativeSelect
						{...control}
						name="tipo"
						options={[{ value: '', label: 'Todos' }, ...kinds]}
						onchange={apply}
						bind:value={kind}
					/>
				{/snippet}
			</Field>
		</div>
	{/if}
	{#if states}
		<div class="grow sm:w-52 sm:grow-0">
			<Field label="Situação">
				{#snippet children(control)}
					<NativeSelect
						{...control}
						name="situacao"
						options={[{ value: '', label: 'Todas' }, ...states]}
						onchange={apply}
						bind:value={state}
					/>
				{/snippet}
			</Field>
		</div>
	{/if}
	{#if archivable}
		<div class="grow sm:w-36 sm:grow-0">
			<!-- "Situação" é a da proposta, quando a lista tem as duas. -->
			<Field label={states ? 'Mostrar' : 'Situação'}>
				{#snippet children(control)}
					<NativeSelect
						{...control}
						name="arquivados"
						options={[
							{ value: '', label: 'Ativos' },
							{ value: '1', label: 'Arquivados' }
						]}
						onchange={apply}
						bind:value={archived}
					/>
				{/snippet}
			</Field>
		</div>
	{/if}
	{#if query.customer}<input type="hidden" name="cliente" value={query.customer} />{/if}
	<Button type="submit">Buscar</Button>
	{#if filtered}
		<!-- eslint-disable svelte/no-navigation-without-resolve -- address vem resolvido do chamador -->
		<a
			href={clearedHref(address, query)}
			class={buttonVariants({ variant: 'ghost' })}
			onclick={clear}
		>
			Limpar
		</a>
		<!-- eslint-enable svelte/no-navigation-without-resolve -->
	{/if}
</form>
