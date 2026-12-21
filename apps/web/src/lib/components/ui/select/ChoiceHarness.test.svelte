<!-- Só para testes: os quatro controles de escolha dentro de um formulário. -->
<script lang="ts">
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import * as RadioGroup from '#lib/components/ui/radio-group/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';

	let plan = $state('mensal');
	let status = $state<string>('');
	const STATUSES = [
		{ value: 'draft', label: 'Rascunho' },
		{ value: 'sent', label: 'Enviada' },
		{ value: 'approved', label: 'Aprovada' }
	];
</script>

<form data-testid="form">
	<Checkbox id="aceite" name="aceite" aria-label="Aceito os termos" />

	<RadioGroup.Root name="plano" bind:value={plan} aria-label="Plano">
		<RadioGroup.Item value="mensal" aria-label="Mensal" />
		<RadioGroup.Item value="anual" aria-label="Anual" />
	</RadioGroup.Root>

	<Switch name="avisos" aria-label="Receber avisos" />

	<Select.Root type="single" name="status" bind:value={status} items={STATUSES}>
		<Select.Trigger aria-label="Status">
			{STATUSES.find((s) => s.value === status)?.label ?? 'Escolha'}
		</Select.Trigger>
		<Select.Content>
			{#each STATUSES as item (item.value)}
				<Select.Item value={item.value} label={item.label} />
			{/each}
		</Select.Content>
	</Select.Root>
</form>
