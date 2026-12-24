<!-- Só para testes: NativeSelect dentro de Field, com o valor vinculado visível. -->
<script lang="ts">
	import { Field } from '#lib/components/ui/field/index.js';
	import { NativeSelect } from './index.js';

	let { error }: { error?: string } = $props();
	let value = $state('viewer');

	const options = [
		{ value: 'admin', label: 'Administrador' },
		{ value: 'sales', label: 'Vendas' },
		{ value: 'viewer', label: 'Leitura' }
	];
</script>

<Field label="Função" description="O que a pessoa pode fazer." {error}>
	{#snippet children(control)}
		<NativeSelect {...control} name="role" {options} bind:value />
	{/snippet}
</Field>
<output data-testid="value">{value}</output>
