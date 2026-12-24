<script lang="ts">
	import PageHeader from '#lib/components/layout/PageHeader.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import { tenantSchema } from '#lib/schemas/tenant.js';
	import { apiForm } from '#lib/utils/api-form.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	// O formulário nasce com os dados da carga e depois se atualiza sozinho.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data.form, tenantSchema);
</script>

<svelte:head>
	<title>{pageTitle('Criar empresa')}</title>
</svelte:head>

<PageHeader
	title="Criar empresa"
	description="Quem cria a empresa vira Dono dela. Se você trabalha por conta própria, pode usar o seu nome."
/>

<form method="POST" {@attach enhance} novalidate class="flex max-w-sm flex-col gap-4">
	<FormAlert message={$message} />
	<Field
		label="Nome da empresa"
		description="Dá para mudar o nome depois. O endereço da empresa no Moxeva nasce dele e não muda."
		error={$errors.name?.[0]}
	>
		{#snippet children(control)}
			<Input {...control} name="name" autocomplete="organization" bind:value={$form.name} />
		{/snippet}
	</Field>
	<Button type="submit" variant="primary" class="self-start" loading={$submitting}>
		Criar empresa
	</Button>
</form>
