<script lang="ts">
	import './layout.css';
	import favicon from '#lib/assets/favicon.svg';
	import { pageTitle } from '#lib/config/brand.js';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<title>{pageTitle()}</title>
</svelte:head>

{@render children()}
