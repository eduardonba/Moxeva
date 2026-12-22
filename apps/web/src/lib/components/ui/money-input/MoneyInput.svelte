<!--
  Campo de valor em reais. Aceita digitação livre e formata ao sair do campo.
  `value` é o decimal canônico ("1234.50") ou null e acompanha cada tecla, para que Enter
  envie o que está na tela. O formulário recebe esse valor por um input oculto com o `name`.
  Texto que não é um valor bloqueia o envio nativo e, se o formulário ignorar isso, segue cru:
  a API recusa, em vez de gravar um campo vazio que a pessoa não pediu.
  `invalid` avisa o formulário para mostrar a mensagem de erro.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import type { HTMLInputAttributes } from 'svelte/elements';
	import { fieldControlClass } from '#lib/components/ui/input/styles.js';
	import { cn } from '#lib/utils/cn.js';
	import { formatMoneyInput, parseMoneyInput } from '#lib/utils/money.js';

	const INVALID_MESSAGE = 'Digite um valor como 1.234,56.';

	let {
		value = $bindable(null),
		invalid = $bindable(false),
		name,
		class: className,
		onblur,
		'aria-invalid': ariaInvalid,
		...rest
	}: Omit<HTMLInputAttributes, 'value' | 'type'> & {
		value?: string | null;
		invalid?: boolean;
	} = $props();

	const toText = (decimal: string | null) => (decimal === null ? '' : formatMoneyInput(decimal));

	let text = $state(untrack(() => toText(value)));
	const unparsed = $derived(text.trim() !== '' && parseMoneyInput(text) === null);

	// Valor trocado por fora (dados carregados, formulário limpo): o texto acompanha.
	// Durante a digitação os dois já batem, e o texto da pessoa não é tocado.
	$effect.pre(() => {
		const next = value;
		untrack(() => {
			if (next === parseMoneyInput(text)) return;
			text = toText(next);
			invalid = false;
		});
	});

	function reportValidity(node: HTMLInputElement) {
		node.setCustomValidity(unparsed ? INVALID_MESSAGE : '');
	}

	function type(next: string) {
		text = next;
		value = parseMoneyInput(next);
		if (!unparsed) invalid = false;
	}

	// O erro só aparece ao sair do campo: "12," ainda é um valor pela metade.
	function normalize(event: FocusEvent & { currentTarget: HTMLInputElement }) {
		const parsed = parseMoneyInput(text);
		if (parsed !== null) text = formatMoneyInput(parsed);
		invalid = unparsed;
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
		bind:value={() => text, type}
		type="text"
		inputmode="decimal"
		autocomplete="off"
		class={cn(fieldControlClass, 'h-9 pl-9 text-right tabular-nums', className)}
		onblur={normalize}
		aria-invalid={ariaInvalid ?? (invalid ? 'true' : undefined)}
		{@attach reportValidity}
		{...rest}
	/>
	{#if name}<input type="hidden" {name} value={value ?? text.trim()} />{/if}
</div>
