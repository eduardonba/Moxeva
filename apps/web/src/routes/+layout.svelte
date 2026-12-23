<script lang="ts">
	import { onMount, type Component } from 'svelte';
	import './layout.css';
	import favicon from '#lib/assets/favicon.svg';
	import { pageTitle } from '#lib/config/brand.js';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();

	// Os avisos não fazem parte da primeira tela: baixam depois que ela já responde.
	let Toaster = $state.raw<Component>();
	onMount(async () => {
		({ Toaster } = await import('#lib/components/ui/sonner/index.js'));
	});
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<title>{pageTitle()}</title>
</svelte:head>

{@render children()}
{#if Toaster}<Toaster />{/if}
