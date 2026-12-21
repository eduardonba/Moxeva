<!--
  Campo de valor em reais. Aceita digitação livre e normaliza ao sair do campo.
  `value` é o decimal canônico ("1234.50") ou null; o formulário recebe esse valor
  por um input oculto com o `name`, nunca o texto formatado.
-->
<script lang="ts">
	import type { HTMLInputAttributes } from 'svelte/elements';
	import { fieldControlClass } from '#lib/components/ui/input/styles.js';
	import { cn } from '#lib/utils/cn.js';
	import { formatMoneyInput, parseMoneyInput } from '#lib/utils/money.js';

	let {
		value = $bindable(null),
		name,
		class: className,
		onblur,
		...rest
	}: Omit<HTMLInputAttributes, 'value' | 'type'> & { value?: string | null } = $props();

	let text = $state(value === null ? '' : formatMoneyInput(value));

	function normalize(event: FocusEvent & { currentTarget: HTMLInputElement }) {
		const parsed = parseMoneyInput(text);
		value = parsed;
		if (parsed !== null) text = formatMoneyInput(parsed);
		onblur?.(event);
	}
</script>

<div class="relative">
	<span
		class="pointer-events-none absolute inset-y-0 left-3 flex items-center text-sm text-fg-muted"
		aria-hidden="true"
	>
		R$
	</span>
	<input
		bind:value={text}
		type="text"
		inputmode="decimal"
		autocomplete="off"
		class={cn(fieldControlClass, 'h-9 pl-9 text-right tabular-nums', className)}
		onblur={normalize}
		{...rest}
	/>
	{#if name}<input type="hidden" {name} value={value ?? ''} />{/if}
</div>
