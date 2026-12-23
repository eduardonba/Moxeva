<script lang="ts">
	import { resolve } from '$app/paths';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import AuthCard from '#lib/features/auth/AuthCard.svelte';
	import CheckEmail from '#lib/features/auth/CheckEmail.svelte';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import { emailSchema } from '#lib/schemas/auth.js';
	import { apiForm } from '#lib/utils/api-form.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	// O formulário nasce com os dados da carga e depois se atualiza sozinho.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data.form, emailSchema);
</script>

{#if $message?.kind === 'link-sent'}
	<CheckEmail
		text="Enviamos um link para continuar o cadastro. Ele vale por 24 horas."
		email={$message.email}
		href={resolve('/(auth)/cadastro')}
	/>
{:else}
	<AuthCard title="Criar conta" description="Enviaremos um link para confirmar seu e-mail.">
		<form method="POST" {@attach enhance} novalidate class="flex flex-col gap-4">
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
			<Button type="submit" variant="primary" loading={$submitting}>Continuar</Button>
		</form>
		{#snippet footer()}
			Já tem conta?
			<a href={resolve('/(auth)/entrar')} class="font-medium text-link hover:underline">Entrar</a>
		{/snippet}
	</AuthCard>
{/if}
