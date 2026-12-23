<!--
  Campo de senha com botão para mostrar o que foi digitado, o que evita erro em frase longa.
  Sem JavaScript o botão não faria nada, por isso ele só aparece depois de a página carregar.
-->
<script lang="ts">
	import Eye from 'phosphor-svelte/lib/Eye';
	import EyeSlash from 'phosphor-svelte/lib/EyeSlash';
	import { onMount } from 'svelte';
	import type { HTMLInputAttributes } from 'svelte/elements';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { cn, type WithElementRef } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		value = $bindable(''),
		class: className,
		...rest
	}: WithElementRef<Omit<HTMLInputAttributes, 'type' | 'value'>> & {
		value?: string | number | null;
	} = $props();

	let interactive = $state(false);
	let visible = $state(false);

	onMount(() => {
		interactive = true;
	});
</script>

<div class="relative">
	<Input
		bind:ref
		bind:value
		type={visible ? 'text' : 'password'}
		autocapitalize="none"
		spellcheck="false"
		class={cn(interactive && 'pr-10', className)}
		{...rest}
	/>
	{#if interactive}
		<button
			type="button"
			class="absolute inset-y-0 right-0 flex w-10 items-center justify-center rounded-md text-fg-muted transition-colors hover:text-fg focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-focus"
			aria-label={visible ? 'Ocultar senha' : 'Mostrar senha'}
			aria-pressed={visible}
			onclick={() => (visible = !visible)}
		>
			<Icon icon={visible ? EyeSlash : Eye} size="sm" />
		</button>
	{/if}
</div>
