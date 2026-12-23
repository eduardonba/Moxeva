<script lang="ts">
	import { resolve } from '$app/paths';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { PasswordInput } from '#lib/components/ui/password-input/index.js';
	import AuthCard from '#lib/features/auth/AuthCard.svelte';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import { loginSchema } from '#lib/schemas/auth.js';
	import { apiForm } from '#lib/utils/api-form.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	// O formulário nasce com os dados da carga e depois se atualiza sozinho.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data.form, loginSchema);
</script>

<AuthCard title="Entrar">
	<form method="POST" {@attach enhance} novalidate class="flex flex-col gap-4">
		{#if data.passwordChanged && !$message}
			<Alert.Root variant="success">
				<Alert.Description>Senha alterada. Entre com a nova senha.</Alert.Description>
			</Alert.Root>
		{/if}
		<FormAlert message={$message} />
		<Field label="E-mail" error={$errors.email?.[0]}>
			{#snippet children(control)}
				<Input
					{...control}
					name="email"
					type="email"
					autocomplete="username"
					bind:value={$form.email}
				/>
			{/snippet}
		</Field>
		<Field label="Senha" error={$errors.password?.[0]}>
			{#snippet children(control)}
				<PasswordInput
					{...control}
					name="password"
					autocomplete="current-password"
					bind:value={$form.password}
				/>
			{/snippet}
		</Field>
		<Button type="submit" variant="primary" loading={$submitting}>Entrar</Button>
		<a
			href={resolve('/(auth)/recuperar-senha')}
			class="self-center text-sm font-medium text-link hover:underline"
		>
			Esqueci minha senha
		</a>
	</form>
	{#snippet footer()}
		Ainda não tem conta?
		<a href={resolve('/(auth)/cadastro')} class="font-medium text-link hover:underline">
			Criar conta
		</a>
	{/snippet}
</AuthCard>
