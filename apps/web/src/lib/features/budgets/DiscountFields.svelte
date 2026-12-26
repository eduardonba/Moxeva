<!-- Desconto em percentual ou em reais. O valor é o texto que a pessoa digitou. -->
<script lang="ts">
	import { DecimalInput } from '#lib/components/ui/decimal-input/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { NativeSelect } from '#lib/components/ui/native-select/index.js';
	import { DISCOUNT_KINDS, discountError, type BudgetData } from '#lib/schemas/budget.js';
	import { formatQuantity, parsePercent } from '#lib/utils/decimal.js';
	import { formatMoneyInput, parseMoneyInput } from '#lib/utils/money.js';

	let {
		kind = $bindable(),
		value = $bindable(),
		label,
		error,
		focusName
	}: {
		kind: BudgetData['discount_kind'];
		value: string;
		label: string;
		error: string | undefined;
		/** Como o editor encontra o campo para levar o foco. */
		focusName: string;
	} = $props();

	const KIND_LABEL = { percent: '%', amount: 'R$' };
	const options = DISCOUNT_KINDS.map((value) => ({ value, label: KIND_LABEL[value] }));
	const percent = $derived(kind === 'percent');
</script>

<Field {label}>
	{#snippet children(control)}
		<div class="flex items-start gap-1.5">
			<div class="min-w-0 grow">
				<DecimalInput
					{...control}
					data-focus={focusName}
					bind:value
					parse={percent ? parsePercent : parseMoneyInput}
					format={percent ? formatQuantity : formatMoneyInput}
					explain={(text: string) => discountError({ discount_kind: kind, discount_value: text })}
					{error}
				/>
			</div>
			<NativeSelect
				class="w-20 shrink-0"
				aria-label="{label}: em percentual ou em reais"
				{options}
				bind:value={kind}
			/>
		</div>
	{/snippet}
</Field>
