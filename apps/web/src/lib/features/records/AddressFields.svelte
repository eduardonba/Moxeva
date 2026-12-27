<!-- Campos de endereço de um cliente ou da empresa. O formulário é de quem usa. -->
<script lang="ts">
	import type { Readable, Writable } from 'svelte/store';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { NativeSelect } from '#lib/components/ui/native-select/index.js';
	import { STATES } from '#lib/config/states.js';
	import type { AddressData } from '#lib/schemas/address.js';

	let {
		form,
		errors
	}: {
		form: Writable<AddressData>;
		errors: Readable<{ [Name in keyof AddressData]?: string[] }>;
	} = $props();

	const TEXTS = [
		{ name: 'street', label: 'Rua', class: 'sm:col-span-4' },
		{ name: 'number', label: 'Número', class: 'sm:col-span-2' },
		{ name: 'complement', label: 'Complemento', class: 'sm:col-span-3' },
		{ name: 'district', label: 'Bairro', class: 'sm:col-span-3' },
		{ name: 'city', label: 'Cidade', class: 'sm:col-span-4' }
	] as const;
</script>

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
		{#each TEXTS as { name, label, class: span } (name)}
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
