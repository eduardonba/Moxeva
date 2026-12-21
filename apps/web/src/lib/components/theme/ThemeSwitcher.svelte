<!-- Seletor de tema: claro, escuro ou do sistema. Grupo de opções acessível por teclado. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { parseTheme, themeCookie, type Theme } from '#lib/theme/theme.js';

	const OPTIONS: { value: Theme; label: string }[] = [
		{ value: 'light', label: 'Claro' },
		{ value: 'dark', label: 'Escuro' },
		{ value: 'system', label: 'Sistema' }
	];

	let current = $state<Theme>('system');
	const buttons = $state<HTMLButtonElement[]>([]);

	onMount(() => {
		current = parseTheme(document.documentElement.dataset.theme);
	});

	function choose(theme: Theme) {
		current = theme;
		document.documentElement.dataset.theme = theme;
		document.cookie = themeCookie(theme, location.protocol === 'https:');
	}

	function onKeydown(event: KeyboardEvent, index: number) {
		const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
		if (step === undefined) return;
		event.preventDefault();
		const next = (index + step + OPTIONS.length) % OPTIONS.length;
		choose(OPTIONS[next].value);
		buttons[next]?.focus();
	}
</script>

<div
	role="radiogroup"
	aria-label="Tema"
	class="inline-flex items-center gap-0.5 rounded-md border border-line p-0.5"
>
	{#each OPTIONS as option, index (option.value)}
		<button
			bind:this={buttons[index]}
			type="button"
			role="radio"
			aria-checked={current === option.value}
			tabindex={current === option.value ? 0 : -1}
			onclick={() => choose(option.value)}
			onkeydown={(event) => onKeydown(event, index)}
			class="rounded-sm px-2 py-1 text-xs text-fg-muted transition-colors duration-(--duration-fast) hover:text-fg aria-checked:bg-selected aria-checked:text-on-selected"
		>
			{option.label}
		</button>
	{/each}
</div>
