<script lang="ts">
	import { resolve } from '$app/paths';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { PasswordInput } from '#lib/components/ui/password-input/index.js';
	import AuthCard from '#lib/features/auth/AuthCard.svelte';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import InvalidLink from '#lib/features/auth/InvalidLink.svelte';
	import { completeSignupSchema } from '#lib/schemas/auth.js';
	import { apiForm } from '#lib/utils/api-form.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	// O formulário nasce com os dados da carga e depois se atualiza sozinho.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data.form, completeSignupSchema);
</script>

{#if data.email === null || $message?.kind === 'invalid-link'}
	<InvalidLink href={resolve('/(auth)/cadastro')} action="Pedir outro link" />
{:else}
	<AuthCard title="Crie sua senha" description="E-mail confirmado. Falta só isto.">
		<form method="POST" {@attach enhance} novalidate class="flex flex-col gap-4">
			<FormAlert message={$message} />
			<Field label="E-mail">
				{#snippet children(control)}
					<Input
						{...control}
						type="email"
						value={data.email}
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
			<Button type="submit" variant="primary" loading={$submitting}>Criar conta</Button>
		</form>
	</AuthCard>
{/if}
