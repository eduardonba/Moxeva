<!-- Suspender a empresa, ou mudar o motivo. Antes dos campos, o que acontece com ela. -->
<script lang="ts">
	import type { SuperValidated } from 'sveltekit-superforms';
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { NativeSelect } from '#lib/components/ui/native-select/index.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import { suspensionSchema, type SuspensionData } from '#lib/schemas/suspension.js';
	import { keepQuery } from '#lib/utils/action.js';
	import { apiForm, type FormMessage } from '#lib/utils/api-form.js';
	import { REASON_OPTIONS } from './platform.js';

	let {
		data,
		slug,
		suspended,
		onsaved
	}: {
		data: SuperValidated<SuspensionData, FormMessage>;
		slug: string;
		suspended: boolean;
		/** A página já foi carregada de novo. */
		onsaved: () => void;
	} = $props();

	// O formulário nasce com os dados da carga e depois se atualiza sozinho.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data, suspensionSchema(slug), {
		onsaved: () => onsaved()
	});
</script>

<form
	method="POST"
	action={keepQuery('?/suspender', page.url)}
	{@attach enhance}
	novalidate
	class="flex max-w-xl flex-col gap-4"
>
	<FormAlert message={$message} />
	{#if !suspended}
		<div class="text-sm">
			<p>Vale na hora, para a empresa inteira. Nada é apagado, e reativar devolve tudo.</p>
			<ul class="mt-2 list-disc ps-5 text-fg-muted">
				<li>As pessoas da empresa continuam lendo e baixando tudo, mas não mudam nada.</li>
				<li>Os links de propostas deixam de abrir. O cliente não fica sabendo da suspensão.</li>
				<li>Ninguém entra por convite.</li>
				<li>Propostas e convites continuam vencendo nas datas deles.</li>
				<li>Ninguém é avisado por e-mail: a empresa descobre ao entrar.</li>
			</ul>
		</div>
	{/if}
	<Field
		label="Motivo"
		description="A empresa vê o motivo, menos quando é um pedido judicial."
		error={$errors.reason?.[0]}
	>
		{#snippet children(control)}
			<NativeSelect
				{...control}
				name="reason"
				options={[{ value: '', label: 'Escolha o motivo' }, ...REASON_OPTIONS]}
				bind:value={$form.reason}
			/>
		{/snippet}
	</Field>
	<Field
		label="Endereço da empresa"
		description="Para conferir, digite {slug}."
		error={$errors.address?.[0]}
	>
		{#snippet children(control)}
			<Input
				{...control}
				name="address"
				autocomplete="off"
				autocapitalize="none"
				spellcheck={false}
				bind:value={$form.address}
			/>
		{/snippet}
	</Field>
	<Button
		type="submit"
		variant={suspended ? undefined : 'danger'}
		class="self-start"
		loading={$submitting}
	>
		{suspended ? 'Mudar o motivo' : 'Suspender empresa'}
	</Button>
</form>
