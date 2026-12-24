<!--
  Lista de opções do próprio navegador, com a aparência dos campos. Funciona sem JavaScript e, no
  celular, abre o seletor do sistema. Para opções com ícone ou busca existe o Select.
-->
<script lang="ts">
	import CaretDown from 'phosphor-svelte/lib/CaretDown';
	import type { HTMLSelectAttributes } from 'svelte/elements';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { fieldControlClass } from '#lib/components/ui/input/index.js';
	import { cn } from '#lib/utils/cn.js';

	let {
		value = $bindable(),
		options,
		class: className,
		...rest
	}: Omit<HTMLSelectAttributes, 'value' | 'multiple' | 'children'> & {
		value?: string;
		options: readonly { value: string; label: string }[];
	} = $props();
</script>

<div class={cn('relative', className)}>
	<select bind:value class={cn(fieldControlClass, 'h-9 appearance-none pe-9')} {...rest}>
		{#each options as option (option.value)}
			<option value={option.value}>{option.label}</option>
		{/each}
	</select>
	<Icon
		icon={CaretDown}
		size="sm"
		class="pointer-events-none absolute inset-y-0 end-3 my-auto text-fg-muted"
	/>
</div>
