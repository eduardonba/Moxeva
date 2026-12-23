<script lang="ts">
	import PageHeader from '#lib/components/layout/PageHeader.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import { nameSchema } from '#lib/schemas/auth.js';
	import { apiForm } from '#lib/utils/api-form.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	// O formulário nasce com os dados da carga e depois se atualiza sozinho.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data.form, nameSchema);
</script>

<svelte:head>
	<title>{pageTitle('Minha conta')}</title>
</svelte:head>

<PageHeader title="Minha conta" />

<form method="POST" {@attach enhance} novalidate class="flex max-w-sm flex-col gap-4">
	<FormAlert message={$message} />
	<Field label="Nome" error={$errors.name?.[0]}>
		{#snippet children(control)}
			<Input {...control} name="name" autocomplete="name" bind:value={$form.name} />
		{/snippet}
	</Field>
	<Field label="E-mail" description="Ainda não é possível trocar o e-mail da conta.">
		{#snippet children(control)}
			<Input
				{...control}
				type="email"
				value={data.me.email}
				readonly
				autocomplete="email"
				class="text-fg-muted"
			/>
		{/snippet}
	</Field>
	<Button type="submit" variant="primary" class="self-start" loading={$submitting}>Salvar</Button>
</form>
