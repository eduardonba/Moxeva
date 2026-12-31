<!-- A senha da conta, de novo, abre a administração por até 8 horas. -->
<script lang="ts">
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { PasswordInput } from '#lib/components/ui/password-input/index.js';
	import AuthCard from '#lib/features/auth/AuthCard.svelte';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import { adminPasswordSchema } from '#lib/schemas/admin.js';
	import { keepQuery } from '#lib/utils/action.js';
	import { apiForm } from '#lib/utils/api-form.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	// O formulário nasce com os dados da carga e depois se atualiza sozinho.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data.form, adminPasswordSchema);
</script>

<div class="flex justify-center sm:pt-12">
	<AuthCard
		title="Administração do Moxeva"
		description="Digite de novo a senha da conta {data.admin
			.email}. A administração fecha depois de 30 minutos sem uso, ou de 8 horas."
	>
		<form
			method="POST"
			action={keepQuery('?/entrar', page.url)}
			{@attach enhance}
			novalidate
			class="flex flex-col gap-4"
		>
			<FormAlert message={$message} />
			<!-- Para o gerenciador de senhas do navegador saber de que conta é. -->
			<input type="hidden" autocomplete="username" value={data.admin.email} />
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
		</form>
	</AuthCard>
</div>
