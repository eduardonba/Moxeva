<!--
  Um contato para adicionar ou editar, dentro de um <details>, que abre também sem JavaScript.
  Cada um tem o próprio formulário: o erro de um não aparece no outro.
-->
<script lang="ts">
	import { untrack, type Snippet } from 'svelte';
	import { get } from 'svelte/store';
	import type { SuperValidated } from 'sveltekit-superforms';
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import { contactSchema, type ContactData } from '#lib/schemas/customer.js';
	import { keepQuery } from '#lib/utils/action.js';
	import { apiForm, type FormMessage } from '#lib/utils/api-form.js';

	let {
		data,
		action,
		id,
		title,
		submitLabel,
		children
	}: {
		data: SuperValidated<ContactData, FormMessage>;
		action: `?/${string}`;
		/** O contato que está sendo editado. */
		id?: string;
		title: Snippet;
		submitLabel: string;
		/** O que mais dá para fazer com o contato. */
		children?: Snippet;
	} = $props();

	let summary = $state<HTMLElement>();

	// Outra ação na mesma página não pode apagar o que está sendo digitado aqui.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data, contactSchema, {
		keepOnReload: true,
		onsaved() {
			open = false;
			summary?.focus();
		}
	});

	// Enviada sem JavaScript, a recusa volta com a página, e fechada ninguém a veria.
	const refused = Object.keys(get(errors)).length > 0 || get(message)?.kind === 'error';
	let open = $state(refused);

	// Fechado, acompanha o que está salvo: outra pessoa pode ter mudado este contato.
	let loaded = untrack(() => data);
	$effect(() => {
		if (open || data === loaded) return;
		loaded = data;
		form.set({ ...data.data });
	});

	const FIELDS = [
		{ name: 'name', label: 'Nome', type: 'text' },
		{ name: 'role', label: 'Cargo', type: 'text' },
		{ name: 'email', label: 'E-mail', type: 'email' },
		{ name: 'phone', label: 'Telefone', type: 'tel' }
	] as const;
</script>

<details bind:open>
	<summary
		bind:this={summary}
		class="max-w-full cursor-pointer truncate rounded-sm font-medium text-link hover:underline"
	>
		{@render title()}
	</summary>
	<div class="flex max-w-sm flex-col items-start gap-4 pt-3 pb-1">
		<form
			method="POST"
			action={keepQuery(action, page.url)}
			{@attach enhance}
			novalidate
			autocomplete="off"
			class="flex w-full flex-col gap-4"
		>
			<FormAlert message={$message?.kind === 'error' ? $message : undefined} />
			{#if id}<input type="hidden" name="id" value={id} />{/if}
			{#each FIELDS as { name, label, type } (name)}
				<Field {label} required={name === 'name'} error={$errors[name]?.[0]}>
					{#snippet children(control)}
						<Input {...control} {name} {type} bind:value={$form[name]} />
					{/snippet}
				</Field>
			{/each}
			<Button type="submit" size="sm" class="self-start" loading={$submitting}>
				{submitLabel}
			</Button>
		</form>
		{@render children?.()}
	</div>
</details>
