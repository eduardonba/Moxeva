<!-- Telas de conta: marca no topo e um cartão no centro. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import Wordmark from '#lib/components/brand/Wordmark.svelte';
	import ThemeSwitcher from '#lib/components/theme/ThemeSwitcher.svelte';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<div class="flex min-h-dvh flex-col">
	<header class="flex h-14 shrink-0 items-center justify-between gap-4 px-4 sm:px-6">
		<a href={resolve('/')} class="rounded-sm"><Wordmark /></a>
		<ThemeSwitcher />
	</header>
	<main class="flex flex-1 items-start justify-center px-4 pt-6 pb-12 sm:items-center sm:pt-0">
		{@render children()}
	</main>
</div>
