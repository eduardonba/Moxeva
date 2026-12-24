<!-- Convite por e-mail. Depois de enviar, o e-mail é limpo e a função fica, para o próximo. -->
<script lang="ts">
	import type { SuperValidated } from 'sveltekit-superforms';
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import type { Role } from '#lib/features/tenants/roles.js';
	import { inviteSchema, type Invite } from '#lib/schemas/invitation.js';
	import { keepQuery } from '#lib/utils/action.js';
	import { apiForm, type FormMessage } from '#lib/utils/api-form.js';
	import RoleField from './RoleField.svelte';

	let { data, roles }: { data: SuperValidated<Invite, FormMessage>; roles: readonly Role[] } =
		$props();

	// Uma ação nas listas da mesma página não pode apagar o convite que está sendo digitado.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data, inviteSchema, {
		keepOnReload: true
	});
</script>

<form
	method="POST"
	action={keepQuery('?/convidar', page.url)}
	{@attach enhance}
	novalidate
	class="flex max-w-sm flex-col gap-4"
>
	<FormAlert message={$message} />
	<Field label="E-mail" error={$errors.email?.[0]}>
		{#snippet children(control)}
			<!-- É o e-mail de outra pessoa: o navegador não deve sugerir o de quem convida. -->
			<Input {...control} name="email" type="email" autocomplete="off" bind:value={$form.email} />
		{/snippet}
	</Field>
	<RoleField {roles} bind:value={$form.role} error={$errors.role?.[0]} />
	<Button type="submit" variant="primary" class="self-start" loading={$submitting}>
		Enviar convite
	</Button>
</form>
