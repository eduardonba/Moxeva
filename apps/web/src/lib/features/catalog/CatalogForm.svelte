<!-- Cadastro e edição de um produto ou serviço. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { SuperValidated } from 'sveltekit-superforms';
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { MoneyInput } from '#lib/components/ui/money-input/index.js';
	import { NativeSelect } from '#lib/components/ui/native-select/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import RecordAlert from '#lib/features/records/RecordAlert.svelte';
	import { catalogSchema, type CatalogData } from '#lib/schemas/catalog.js';
	import { keepQuery } from '#lib/utils/action.js';
	import { apiForm, type FormMessage } from '#lib/utils/api-form.js';
	import { KIND_OPTIONS } from './item.js';

	let {
		data,
		action,
		submitLabel,
		priceHint,
		itemHref,
		children
	}: {
		data: SuperValidated<CatalogData, FormMessage>;
		action?: `?/${string}`;
		submitLabel: string;
		priceHint?: string;
		/** Endereço já resolvido (resolve() de $app/paths) de um item. */
		itemHref: (id: string) => string;
		/** Ao lado do botão de salvar. */
		children?: Snippet;
	} = $props();

	// Arquivar, na mesma página, não pode apagar o que está sendo digitado aqui.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data, catalogSchema, {
		keepOnReload: true
	});

	const UNITS = ['un', 'hora', 'dia', 'mês', 'm²', 'kg'];
	const units = $props.id();
</script>

<form
	method="POST"
	action={action && keepQuery(action, page.url)}
	{@attach enhance}
	novalidate
	autocomplete="off"
	class="flex max-w-2xl flex-col gap-4"
>
	<RecordAlert message={$message} href={itemHref} />
	<input type="hidden" name="revision" value={$form.revision} />

	<div class="grid gap-4 sm:grid-cols-6">
		<div class="sm:col-span-2">
			<Field label="Tipo" error={$errors.kind?.[0]}>
				{#snippet children(control)}
					<NativeSelect {...control} name="kind" options={KIND_OPTIONS} bind:value={$form.kind} />
				{/snippet}
			</Field>
		</div>
		<div class="sm:col-span-4">
			<Field label="Nome" required error={$errors.name?.[0]}>
				{#snippet children(control)}
					<Input {...control} name="name" bind:value={$form.name} />
				{/snippet}
			</Field>
		</div>
		<div class="sm:col-span-2">
			<Field label="Código" error={$errors.code?.[0]}>
				{#snippet children(control)}
					<Input {...control} name="code" bind:value={$form.code} />
				{/snippet}
			</Field>
		</div>
		<div class="sm:col-span-2">
			<Field label="Unidade" required error={$errors.unit?.[0]}>
				{#snippet children(control)}
					<Input {...control} name="unit" list={units} bind:value={$form.unit} />
				{/snippet}
			</Field>
			<datalist id={units}>
				{#each UNITS as unit (unit)}<option value={unit}></option>{/each}
			</datalist>
		</div>
		<div class="sm:col-span-2">
			<Field label="Preço" required description={priceHint} error={$errors.unit_price?.[0]}>
				{#snippet children(control)}
					<MoneyInput
						{...control}
						name="unit_price"
						bind:value={() => $form.unit_price, (next) => ($form.unit_price = next ?? '')}
					/>
				{/snippet}
			</Field>
		</div>
	</div>

	<Field label="Descrição" error={$errors.description?.[0]}>
		{#snippet children(control)}
			<Textarea {...control} name="description" rows={3} bind:value={$form.description} />
		{/snippet}
	</Field>

	<div class="flex flex-wrap gap-3">
		<Button type="submit" variant="primary" loading={$submitting}>{submitLabel}</Button>
		{@render children?.()}
	</div>
</form>
