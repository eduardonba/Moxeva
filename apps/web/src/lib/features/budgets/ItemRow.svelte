<!-- Um item do orçamento em edição. O total vem da API e fica apagado enquanto não vale. -->
<script lang="ts">
	import ArrowDown from 'phosphor-svelte/lib/ArrowDown';
	import ArrowUp from 'phosphor-svelte/lib/ArrowUp';
	import Trash from 'phosphor-svelte/lib/Trash';
	import { Button } from '#lib/components/ui/button/index.js';
	import { DecimalInput } from '#lib/components/ui/decimal-input/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { MoneyInput } from '#lib/components/ui/money-input/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { priceError } from '#lib/schemas/budget.js';
	import { formatQuantity, parseQuantity, quantityError } from '#lib/utils/decimal.js';
	import { formatCurrency } from '#lib/utils/format.js';
	import DiscountFields from './DiscountFields.svelte';
	import type { Editor, Row } from './editor.svelte.js';

	let {
		editor,
		row = $bindable(),
		position,
		last
	}: {
		editor: Editor;
		row: Row;
		/** Contando do 1. */
		position: number;
		last: boolean;
	} = $props();

	let priceUnread = $state(false);

	const name = $derived(row.name.trim() || `item ${position}`);
	const total = $derived(editor.lineTotal(row.key));
	const error = (field: string) => editor.error(field, row.key);
	const focusName = (field: string) => `${row.key}.${field}`;
</script>

<!-- As colunas seguem o espaço dos itens, e não o da tela: o resumo e o menu ficam ao lado. -->
<li class="@container">
	<div
		role="group"
		aria-label="Item {position}: {name}"
		class="flex scroll-m-4 flex-col gap-3 border-t border-line py-4"
	>
		<div class="flex items-end gap-2">
			<div class="min-w-0 grow">
				<Field label="Item {position}" required error={error('name')}>
					{#snippet children(control)}
						<Input
							{...control}
							aria-label="Nome do item {position}"
							data-focus={focusName('name')}
							bind:value={row.name}
						/>
					{/snippet}
				</Field>
			</div>
			<div class={['flex', error('name') && 'mb-5.5']}>
				<Button
					variant="ghost"
					size="icon"
					aria-label="Subir {name}"
					data-focus={focusName('up')}
					disabled={position === 1}
					onclick={() => editor.move(row.key, -1)}
				>
					<Icon icon={ArrowUp} size="sm" />
				</Button>
				<Button
					variant="ghost"
					size="icon"
					aria-label="Descer {name}"
					data-focus={focusName('down')}
					disabled={last}
					onclick={() => editor.move(row.key, 1)}
				>
					<Icon icon={ArrowDown} size="sm" />
				</Button>
				<Button
					variant="ghost"
					size="icon"
					aria-label="Remover {name}"
					onclick={() => editor.remove(row.key)}
				>
					<Icon icon={Trash} size="sm" />
				</Button>
			</div>
		</div>
		<Field label="Descrição" error={error('description')}>
			{#snippet children(control)}
				<Textarea
					{...control}
					rows={1}
					class="field-sizing-content min-h-9 py-1.5"
					data-focus={focusName('description')}
					bind:value={row.description}
				/>
			{/snippet}
		</Field>
		<div
			class="grid grid-cols-[minmax(0,2fr)_minmax(0,3fr)] items-start gap-3 @lg:grid-cols-[6rem_5rem_1fr_1fr]"
		>
			<Field label="Quantidade" required>
				{#snippet children(control)}
					<DecimalInput
						{...control}
						data-focus={focusName('quantity')}
						bind:value={row.quantity}
						parse={parseQuantity}
						format={formatQuantity}
						explain={quantityError}
						error={error('quantity') ?? error('')}
					/>
				{/snippet}
			</Field>
			<Field label="Unidade" required error={error('unit')}>
				{#snippet children(control)}
					<Input {...control} data-focus={focusName('unit')} bind:value={row.unit} />
				{/snippet}
			</Field>
			<Field
				label="Preço"
				required
				error={error('unit_price') ?? (priceUnread ? priceError(row.unit_price) : undefined)}
			>
				{#snippet children(control)}
					<MoneyInput
						{...control}
						data-focus={focusName('unit_price')}
						bind:value={() => row.unit_price, (typed) => (row.unit_price = typed ?? '')}
						bind:invalid={priceUnread}
					/>
				{/snippet}
			</Field>
			<DiscountFields
				label="Desconto"
				bind:kind={row.discount_kind}
				bind:value={row.discount_value}
				error={error('discount')}
				focusName={focusName('discount')}
			/>
		</div>
		<p class="text-right text-sm">
			<span class="text-fg-muted">Total do item</span>
			<span
				class={[
					'font-medium wrap-anywhere tabular-nums transition-colors duration-(--duration-fast)',
					!editor.totals.fresh && 'text-fg-muted'
				]}
			>
				{total ? formatCurrency(total) : '—'}
			</span>
		</p>
	</div>
</li>
