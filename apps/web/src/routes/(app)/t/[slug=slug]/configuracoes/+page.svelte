<script lang="ts">
	import { resolve } from '$app/paths';
	import { PageHeader } from '#lib/components/layout/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import LogoForm from '#lib/features/tenants/LogoForm.svelte';
	import TenantProfile from '#lib/features/tenants/TenantProfile.svelte';
	import AddressFields from '#lib/features/records/AddressFields.svelte';
	import { profileSchema } from '#lib/schemas/profile.js';
	import { tenantSchema } from '#lib/schemas/tenant.js';
	import { apiForm } from '#lib/utils/api-form.js';
	import type { PageProps } from './$types';

	let { data, form: result }: PageProps = $props();

	// Os formulários nascem com os dados da carga e depois se atualizam sozinhos. Salvar um não
	// apaga o que foi digitado no outro.
	// svelte-ignore state_referenced_locally
	const naming = apiForm(data.nameForm, tenantSchema, { keepOnReload: true });
	// svelte-ignore state_referenced_locally
	const profile = apiForm(data.profileForm, profileSchema, { keepOnReload: true });

	const { form: name, errors: nameErrors, message: nameMessage, submitting: savingName } = naming;
	const { form, errors, message, submitting } = profile;
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: configurações`)}</title>
</svelte:head>

{#snippet audit()}
	<Button
		href={resolve('/(app)/t/[slug=slug]/configuracoes/auditoria', { slug: data.tenant.slug })}
	>
		Auditoria
	</Button>
{/snippet}

<PageHeader
	title="Configurações"
	actions={data.tenant.permissions.includes('audit.read') ? audit : undefined}
/>

{#if data.tenant.suspension}
	<TenantProfile tenant={data.tenant} profile={data.profileForm.data} />
{:else}
	<form
		method="POST"
		action="?/nome"
		{@attach naming.enhance}
		novalidate
		class="flex max-w-sm flex-col gap-4"
	>
		<FormAlert message={$nameMessage} />
		<Field label="Nome da empresa" error={$nameErrors.name?.[0]}>
			{#snippet children(control)}
				<Input {...control} name="name" autocomplete="organization" bind:value={$name.name} />
			{/snippet}
		</Field>
		<Field
			label="Endereço no site"
			description="O endereço não muda, para os links antigos continuarem funcionando."
		>
			{#snippet children(control)}
				<!-- Sem `resolve()`: no servidor ele devolve um endereço relativo, e este é para ler. -->
				<Input {...control} value="/t/{data.tenant.slug}" readonly class="text-fg-muted" />
			{/snippet}
		</Field>
		<Button type="submit" variant="primary" class="self-start" loading={$savingName}>Salvar</Button>
	</form>

	<LogoForm
		tenant={data.tenant}
		address={resolve('/(app)/t/[slug=slug]/configuracoes', { slug: data.tenant.slug })}
		notice={result && 'notice' in result ? result.notice : undefined}
		confirming={Boolean(result && 'confirming' in result)}
	/>

	<form
		method="POST"
		action="?/dados"
		{@attach profile.enhance}
		novalidate
		aria-labelledby="dados"
		class="flex max-w-2xl flex-col gap-8 border-t border-line pt-8"
	>
		<div class="flex flex-col gap-1">
			<h2 id="dados" class="font-semibold">Dados da empresa</h2>
			<p class="text-sm text-fg-muted">
				O que você preencher aparece nas propostas, junto do nome. Nada aqui é obrigatório.
			</p>
		</div>
		<FormAlert message={$message} />
		<div class="grid gap-4 sm:grid-cols-6">
			<div class="sm:col-span-6">
				<Field label="Razão social" error={$errors.legal_name?.[0]}>
					{#snippet children(control)}
						<Input {...control} name="legal_name" bind:value={$form.legal_name} />
					{/snippet}
				</Field>
			</div>
			<div class="sm:col-span-6">
				<Field
					label="CPF ou CNPJ"
					description="Aparece nas suas propostas, inclusive se for um CPF."
					error={$errors.document?.[0]}
				>
					{#snippet children(control)}
						<Input {...control} name="document" bind:value={$form.document} />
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

		<AddressFields {form} {errors} />

		<Field
			label="Condições padrão"
			description="Entram em toda proposta nova, e você pode mudar em cada uma. As que já foram enviadas não mudam."
			error={$errors.proposal_terms?.[0]}
		>
			{#snippet children(control)}
				<Textarea {...control} name="proposal_terms" rows={8} bind:value={$form.proposal_terms} />
			{/snippet}
		</Field>

		<Button type="submit" variant="primary" class="self-start" loading={$submitting}>
			Salvar dados
		</Button>
	</form>
{/if}
