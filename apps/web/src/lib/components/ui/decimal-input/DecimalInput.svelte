<!--
  Campo de número com casas decimais, como quantidade e percentual. Aceita digitação livre e formata
  ao sair do campo. `value` é sempre o texto que está na tela: "1.5" digitado por engano continua
  sendo um erro, e não vira o decimal 1.5 da API. Quem envia converte com o mesmo `parse`.
  O erro aparece só ao sair, porque "1," ainda é um número pela metade. `error` é o que veio de fora,
  como da API, e aparece no lugar dele.
-->
<script lang="ts">
	import type { HTMLInputAttributes } from 'svelte/elements';
	import { fieldControlClass } from '#lib/components/ui/input/styles.js';
	import { cn } from '#lib/utils/cn.js';

	const generatedId = $props.id();

	let {
		value = $bindable(''),
		parse,
		format,
		explain,
		error,
		suffix,
		id = generatedId,
		class: className,
		onblur,
		oninput,
		'aria-describedby': describedBy,
		'aria-invalid': invalid,
		...rest
	}: Omit<HTMLInputAttributes, 'value' | 'type'> & {
		value?: string;
		/** Texto → decimal da API, ou null se não vale. */
		parse: (text: string) => string | null;
		format: (decimal: string) => string;
		/** Por que não vale e como corrigir. */
		explain: (text: string) => string | undefined;
		error?: string;
		suffix?: string;
	} = $props();

	let left = $state(false);
	const message = $derived(error ?? (left ? explain(value) : undefined));
	const errorId = $derived(`${id}-invalid`);

	function leave(event: FocusEvent & { currentTarget: HTMLInputElement }) {
		const decimal = parse(value);
		if (decimal !== null) value = format(decimal);
		left = true;
		onblur?.(event);
	}

	function type(event: Event & { currentTarget: HTMLInputElement }) {
		left = false;
		oninput?.(event);
	}
</script>

<div>
	<div class="relative">
		<input
			{id}
			bind:value
			type="text"
			inputmode="decimal"
			autocomplete="off"
			class={cn(fieldControlClass, 'h-9 text-right tabular-nums', suffix && 'pr-8', className)}
			onblur={leave}
			oninput={type}
			aria-invalid={message ? 'true' : invalid}
			aria-describedby={[describedBy, message && errorId].filter(Boolean).join(' ') || undefined}
			{...rest}
		/>
		{#if suffix}
			<span
				class="pointer-events-none absolute inset-y-0 right-3 flex items-center text-sm text-fg-muted"
				aria-hidden="true"
			>
				{suffix}
			</span>
		{/if}
	</div>
	{#if message}<p id={errorId} class="mt-1.5 text-xs text-danger-fg">{message}</p>{/if}
</div>
