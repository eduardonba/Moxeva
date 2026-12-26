<!-- Convite aberto pelo link do e-mail. O que a página pede depende de quem já tem conta e entrou. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { PasswordInput } from '#lib/components/ui/password-input/index.js';
	import AuthCard from '#lib/features/auth/AuthCard.svelte';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import InvalidLink from '#lib/features/auth/InvalidLink.svelte';
	import { ROLE_LABEL } from '#lib/features/tenants/roles.js';
	import { completeSignupSchema } from '#lib/schemas/auth.js';
	import { keepQuery } from '#lib/utils/action.js';
	import { apiForm } from '#lib/utils/api-form.js';
	import { clearTabDrafts } from '#lib/utils/tab-draft.js';
	import type { PageProps } from './$types';

	let { data, form: result }: PageProps = $props();

	// O formulário nasce com os dados da carga e depois se atualiza sozinho.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data.form, completeSignupSchema);

	const invalid = $derived(
		(result && 'invalidLink' in result) || $message?.kind === 'invalid-link'
	);
	const invitation = $derived(invalid ? null : data.invitation);
	const acceptError = $derived(result && 'acceptError' in result ? result.acceptError : undefined);

	// Sem `resolve()`: no servidor ele devolve um endereço relativo, que a volta depois do login recusa.
	const token = $derived(encodeURIComponent(page.url.searchParams.get('token') ?? ''));
	const here = $derived(`${page.url.pathname}?token=${token}`);
	const login = $derived(`${resolve('/(auth)/entrar')}?voltar=${encodeURIComponent(here)}`);
</script>

{#if !invitation}
	<InvalidLink
		href={data.account ? resolve('/(app)/empresas') : resolve('/(auth)/entrar')}
		action={data.account ? 'Ver suas empresas' : 'Entrar'}
		description="Se você já aceitou o convite, a empresa está na sua lista."
	/>
{:else}
	<AuthCard
		title="Entrar em {invitation.tenant}"
		description="{invitation.invited_by} convidou você, com a função {ROLE_LABEL[invitation.role]}."
	>
		{#if data.account?.invited}
			<ActionForm action="?/aceitar" class="flex flex-col gap-4">
				{#snippet children(pending)}
					<FormAlert message={acceptError ? { kind: 'error', text: acceptError } : undefined} />
					<p class="text-sm break-words">
						Você entrou como <strong class="font-medium">{data.account?.email}</strong>.
					</p>
					<Button type="submit" variant="primary" loading={pending}>Aceitar convite</Button>
				{/snippet}
			</ActionForm>
		{:else if data.account}
			<!-- O que ficou por salvar nesta aba não pode ficar para quem entrar depois. -->
			<form
				method="POST"
				action={resolve('/sair')}
				onsubmit={clearTabDrafts}
				class="flex flex-col gap-4"
			>
				<p class="text-sm break-words">
					O convite é para <strong class="font-medium">{invitation.email}</strong>, e você entrou
					como
					<strong class="font-medium">{data.account.email}</strong>.
				</p>
				<input type="hidden" name="voltar" value={here} />
				<Button type="submit" variant="primary">Sair e usar o e-mail convidado</Button>
			</form>
		{:else if invitation.has_account}
			<p class="text-sm break-words">
				O convite é para <strong class="font-medium">{invitation.email}</strong>. Entre nessa conta
				para aceitar.
			</p>
			<Button href={login} variant="primary">Entrar para aceitar</Button>
		{:else}
			<form
				method="POST"
				action={keepQuery('?/criar-conta', page.url)}
				{@attach enhance}
				novalidate
				class="flex flex-col gap-4"
			>
				<FormAlert message={$message} />
				<Field label="E-mail">
					{#snippet children(control)}
						<Input
							{...control}
							type="email"
							value={invitation.email}
							readonly
							autocomplete="username"
							class="text-fg-muted"
						/>
					{/snippet}
				</Field>
				<Field label="Seu nome" error={$errors.name?.[0]}>
					{#snippet children(control)}
						<Input {...control} name="name" autocomplete="name" bind:value={$form.name} />
					{/snippet}
				</Field>
				<Field
					label="Senha"
					description="Use 12 caracteres ou mais. Uma frase funciona bem."
					error={$errors.password?.[0]}
				>
					{#snippet children(control)}
						<PasswordInput
							{...control}
							name="password"
							autocomplete="new-password"
							bind:value={$form.password}
						/>
					{/snippet}
				</Field>
				<Button type="submit" variant="primary" loading={$submitting}>Criar conta e entrar</Button>
			</form>
		{/if}
	</AuthCard>
{/if}
