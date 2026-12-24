<script lang="ts">
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { NativeSelect } from '#lib/components/ui/native-select/index.js';
	import * as RadioGroup from '#lib/components/ui/radio-group/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import { PROPOSAL_STATUS_LABEL, PROPOSAL_STATUSES } from '#lib/features/proposals/status.js';
	import CatalogSection from './CatalogSection.svelte';
	import Group from './Group.svelte';

	const STATUS_ITEMS = PROPOSAL_STATUSES.map((value) => ({
		value,
		label: PROPOSAL_STATUS_LABEL[value]
	}));

	let plan = $state('mensal');
	let status = $state('');
	let nativeStatus = $state<string>(STATUS_ITEMS[0].value);
</script>

<CatalogSection id="escolha" title="Escolha" description="Caixas, opções, chaves e listas.">
	<Group title="Caixa de seleção">
		<div class="flex items-center gap-2">
			<Checkbox id="cb-1" />
			<Label for="cb-1">Enviar cópia por e-mail</Label>
		</div>
		<div class="flex items-center gap-2">
			<Checkbox id="cb-2" checked />
			<Label for="cb-2">Lembrar antes de expirar</Label>
		</div>
		<div class="flex items-center gap-2">
			<Checkbox id="cb-3" disabled />
			<Label for="cb-3">Indisponível no plano atual</Label>
		</div>
	</Group>
	<Group title="Opções">
		<RadioGroup.Root bind:value={plan} aria-label="Cobrança" class="flex gap-4">
			<div class="flex items-center gap-2">
				<RadioGroup.Item value="mensal" id="rg-mensal" />
				<Label for="rg-mensal">Mensal</Label>
			</div>
			<div class="flex items-center gap-2">
				<RadioGroup.Item value="anual" id="rg-anual" />
				<Label for="rg-anual">Anual</Label>
			</div>
		</RadioGroup.Root>
	</Group>
	<Group title="Chave">
		<div class="flex items-center gap-2">
			<Switch id="sw-1" checked />
			<Label for="sw-1">Avisos de visualização</Label>
		</div>
		<div class="flex items-center gap-2">
			<Switch id="sw-2" disabled />
			<Label for="sw-2">Assinatura digital (em breve)</Label>
		</div>
	</Group>
	<Group title="Lista">
		<Select.Root type="single" bind:value={status} items={STATUS_ITEMS}>
			<Select.Trigger aria-label="Status da proposta" class="w-56">
				{STATUS_ITEMS.find((item) => item.value === status)?.label ?? 'Escolha um status'}
			</Select.Trigger>
			<Select.Content>
				{#each STATUS_ITEMS as item (item.value)}
					<Select.Item value={item.value} label={item.label} />
				{/each}
			</Select.Content>
		</Select.Root>
	</Group>
	<Group title="Lista do navegador">
		<NativeSelect
			aria-label="Status da proposta, na lista do navegador"
			options={STATUS_ITEMS}
			bind:value={nativeStatus}
			class="w-56"
		/>
	</Group>
</CatalogSection>
