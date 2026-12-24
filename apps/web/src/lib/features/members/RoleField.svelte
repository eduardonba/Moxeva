<!-- Escolha da função de alguém, com uma frase que explica a escolhida. -->
<script lang="ts">
	import { Field } from '#lib/components/ui/field/index.js';
	import { NativeSelect } from '#lib/components/ui/native-select/index.js';
	import { ROLE_HINT, ROLE_LABEL, type Role } from '#lib/features/tenants/roles.js';

	let {
		value = $bindable(),
		roles,
		error
	}: { value: Role; roles: readonly Role[]; error?: string } = $props();

	const options = $derived(roles.map((role) => ({ value: role, label: ROLE_LABEL[role] })));
</script>

<Field label="Função" description={ROLE_HINT[value]} {error}>
	{#snippet children(control)}
		<NativeSelect {...control} name="role" {options} bind:value />
	{/snippet}
</Field>
