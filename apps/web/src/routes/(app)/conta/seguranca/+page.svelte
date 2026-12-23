<script lang="ts">
	import PageHeader from '#lib/components/layout/PageHeader.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { PasswordInput } from '#lib/components/ui/password-input/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import SessionList from '#lib/features/account/SessionList.svelte';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import { changePasswordSchema } from '#lib/schemas/auth.js';
	import { apiForm, type FormMessage } from '#lib/utils/api-form.js';
	import type { PageProps } from './$types';

	let { data, form: result }: PageProps = $props();

	// O formulário nasce com os dados da carga e depois se atualiza sozinho.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data.form, changePasswordSchema);

	const sessionsMessage = $derived.by((): FormMessage | undefined => {
		if (!result) return;
		if ('sessionsError' in result && result.sessionsError) {
			return { kind: 'error', text: result.sessionsError };
		}
		if ('sessionsMessage' in result && result.sessionsMessage) {
			return { kind: 'success', text: result.sessionsMessage };
		}
	});
</script>

<svelte:head>
	<title>{pageTitle('Segurança')}</title>
</svelte:head>

<PageHeader title="Segurança" />

<section aria-labelledby="senha" class="flex flex-col gap-4">
	<div class="flex flex-col gap-1">
		<h2 id="senha" class="font-semibold">Senha</h2>
		<p class="text-sm text-fg-muted">
			Ao trocar a senha, os outros dispositivos são desconectados.
		</p>
	</div>
	<form
		method="POST"
		action="?/senha"
		{@attach enhance}
		novalidate
		class="flex max-w-sm flex-col gap-4"
	>
		<FormAlert message={$message} />
		<!-- Diz ao gerenciador de senhas de qual conta é a senha nova. -->
		<input type="text" value={data.me.email} autocomplete="username" readonly hidden />
		<Field label="Senha atual" error={$errors.current_password?.[0]}>
			{#snippet children(control)}
				<PasswordInput
					{...control}
					name="current_password"
					autocomplete="current-password"
					bind:value={$form.current_password}
				/>
			{/snippet}
		</Field>
		<Field
			label="Senha nova"
			description="Use 12 caracteres ou mais. Uma frase funciona bem."
			error={$errors.new_password?.[0]}
		>
			{#snippet children(control)}
				<PasswordInput
					{...control}
					name="new_password"
					autocomplete="new-password"
					bind:value={$form.new_password}
				/>
			{/snippet}
		</Field>
		<Button type="submit" variant="primary" class="self-start" loading={$submitting}>
			Trocar senha
		</Button>
	</form>
</section>

<section aria-labelledby="dispositivos" class="flex flex-col gap-4">
	<div class="flex flex-col gap-1">
		<h2 id="dispositivos" class="font-semibold">Dispositivos conectados</h2>
		<p class="text-sm text-fg-muted">Não reconhece algum? Desconecte-o e troque a senha.</p>
	</div>
	<FormAlert message={sessionsMessage} />
	<SessionList sessions={data.sessions} now={data.now} />
</section>
