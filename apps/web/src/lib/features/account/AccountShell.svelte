<!-- Páginas da pessoa, fora de qualquer empresa: marca, tema e menu no topo, conteúdo no centro. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { resolve } from '$app/paths';
	import Wordmark from '#lib/components/brand/Wordmark.svelte';
	import ThemeSwitcher from '#lib/components/theme/ThemeSwitcher.svelte';
	import UserMenu from './UserMenu.svelte';

	let { name, email, children }: { name: string; email: string; children: Snippet } = $props();
</script>

<div class="flex min-h-dvh flex-col">
	<header
		class="flex h-14 shrink-0 items-center gap-3 border-b border-line bg-surface px-4 sm:px-6"
	>
		<a href={resolve('/')} class="rounded-sm"><Wordmark /></a>
		<div class="ml-auto flex min-w-0 items-center gap-2">
			<div class="hidden sm:block"><ThemeSwitcher /></div>
			<UserMenu {name} {email} />
		</div>
	</header>
	<main class="mx-auto flex w-full max-w-2xl flex-1 flex-col gap-8 px-4 py-8 sm:px-6">
		{@render children()}
		<!-- No celular o seletor não cabe no cabeçalho. -->
		<div class="mt-auto sm:hidden"><ThemeSwitcher /></div>
	</main>
</div>
