<!-- Cadastro e edição de um cliente. Só o nome é obrigatório. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import type { SuperValidated } from 'sveltekit-superforms';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { NativeSelect } from '#lib/components/ui/native-select/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { STATES } from '#lib/config/states.js';
	import RecordAlert from '#lib/features/records/RecordAlert.svelte';
	import { customerSchema, type CustomerData } from '#lib/schemas/customer.js';
	import { apiForm, type FormMessage } from '#lib/utils/api-form.js';
	import { DOCUMENT_LABEL, KIND_OPTIONS } from './customer.js';

	let {
		data,
		submitLabel,
		cancelHref,
		customerHref
	}: {
		data: SuperValidated<CustomerData, FormMessage>;
		submitLabel: string;
		/** Endereços já resolvidos (resolve() de $app/paths). */
		cancelHref: string;
		customerHref: (id: string) => string;
	} = $props();

	// O formulário nasce com os dados da carga e depois se atualiza sozinho.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data, customerSchema, {
		linked: { kind: ['document'] }
	});

	// Sem JavaScript o rótulo não acompanha o tipo, então vale para os dois.
	let mounted = $state(false);
	onMount(() => {
		mounted = true;
	});

	const ADDRESS_TEXT = [
		{ name: 'street', label: 'Rua', class: 'sm:col-span-4' },
		{ name: 'number', label: 'Número', class: 'sm:col-span-2' },
		{ name: 'complement', label: 'Complemento', class: 'sm:col-span-3' },
		{ name: 'district', label: 'Bairro', class: 'sm:col-span-3' },
		{ name: 'city', label: 'Cidade', class: 'sm:col-span-4' }
	] as const;
</script>

<!-- São dados de outra pessoa: o navegador não deve sugerir os de quem cadastra. -->
<form
	method="POST"
	{@attach enhance}
	novalidate
	autocomplete="off"
	class="flex max-w-2xl flex-col gap-8"
>
	<RecordAlert message={$message} href={customerHref} />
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
			<Field
				label={mounted ? DOCUMENT_LABEL[$form.kind] : 'CPF ou CNPJ'}
				error={$errors.document?.[0]}
			>
				{#snippet children(control)}
					<Input {...control} name="document" bind:value={$form.document} />
				{/snippet}
			</Field>
		</div>
		<div class="sm:col-span-6">
			<Field label="Nome" required error={$errors.name?.[0]}>
				{#snippet children(control)}
					<Input {...control} name="name" bind:value={$form.name} />
				{/snippet}
			</Field>
		</div>
		<div class="sm:col-span-3">
			<Field label="E-mail" error={$errors.email?.[0]}>
				{#snippet children(control)}
					<Input {...control} name="email" type="email" bind:value={$form.email} />
				{/snippet}
			</Field>
		</div>
		<div class="sm:col-span-3">
			<Field label="Telefone" error={$errors.phone?.[0]}>
				{#snippet children(control)}
					<Input {...control} name="phone" type="tel" bind:value={$form.phone} />
				{/snippet}
			</Field>
		</div>
	</div>

	<fieldset class="flex flex-col gap-4">
		<legend class="mb-4 font-semibold">Endereço</legend>
		<div class="grid gap-4 sm:grid-cols-6">
			<div class="sm:col-span-2">
				<Field label="CEP" error={$errors.postal_code?.[0]}>
					{#snippet children(control)}
						<Input
							{...control}
							name="postal_code"
							inputmode="numeric"
							bind:value={$form.postal_code}
						/>
					{/snippet}
				</Field>
			</div>
			{#each ADDRESS_TEXT as { name, label, class: span } (name)}
				<div class={[span, name === 'street' && 'sm:col-start-3']}>
					<Field {label} error={$errors[name]?.[0]}>
						{#snippet children(control)}
							<Input {...control} {name} bind:value={$form[name]} />
						{/snippet}
					</Field>
				</div>
			{/each}
			<div class="sm:col-span-2">
				<Field label="Estado" error={$errors.state?.[0]}>
					{#snippet children(control)}
						<NativeSelect
							{...control}
							name="state"
							options={[{ value: '', label: 'Não informado' }, ...STATES]}
							bind:value={$form.state}
						/>
					{/snippet}
				</Field>
			</div>
		</div>
	</fieldset>

	<Field label="Observações" description="Só a sua equipe vê." error={$errors.notes?.[0]}>
		{#snippet children(control)}
			<Textarea {...control} name="notes" rows={4} bind:value={$form.notes} />
		{/snippet}
	</Field>

	<div class="flex flex-wrap gap-3">
		<Button type="submit" variant="primary" loading={$submitting}>{submitLabel}</Button>
		<Button href={cancelHref} variant="ghost">Cancelar</Button>
	</div>
</form>
