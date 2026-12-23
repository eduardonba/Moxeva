<script lang="ts">
	import { resolve } from '$app/paths';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { PasswordInput } from '#lib/components/ui/password-input/index.js';
	import AuthCard from '#lib/features/auth/AuthCard.svelte';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import InvalidLink from '#lib/features/auth/InvalidLink.svelte';
	import { newPasswordSchema } from '#lib/schemas/auth.js';
	import { apiForm } from '#lib/utils/api-form.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	// O formulário nasce com os dados da carga e depois se atualiza sozinho.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data.form, newPasswordSchema);
</script>

{#if !data.validLink || $message?.kind === 'invalid-link'}
	<InvalidLink href={resolve('/(auth)/recuperar-senha')} action="Pedir outro link" />
{:else}
	<AuthCard
		title="Nova senha"
		description="Ao salvar, todos os dispositivos conectados à sua conta saem dela."
	>
		<form method="POST" {@attach enhance} novalidate class="flex flex-col gap-4">
			<FormAlert message={$message} />
			<Field
				label="Nova senha"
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
			<Button type="submit" variant="primary" loading={$submitting}>Salvar nova senha</Button>
		</form>
	</AuthCard>
{/if}
