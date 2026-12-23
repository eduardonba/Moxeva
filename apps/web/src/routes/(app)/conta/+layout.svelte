<!-- Área da conta, fora de qualquer empresa. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import Wordmark from '#lib/components/brand/Wordmark.svelte';
	import ThemeSwitcher from '#lib/components/theme/ThemeSwitcher.svelte';
	import UserMenu from '#lib/features/account/UserMenu.svelte';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();

	const TABS = [
		{ id: '/(app)/conta', label: 'Minha conta' },
		{ id: '/(app)/conta/seguranca', label: 'Segurança' }
	] as const;
</script>

<div class="flex min-h-dvh flex-col">
	<header
		class="flex h-14 shrink-0 items-center gap-3 border-b border-line bg-surface px-4 sm:px-6"
	>
		<a href={resolve('/')} class="rounded-sm"><Wordmark /></a>
		<div class="ml-auto flex min-w-0 items-center gap-2">
			<div class="hidden sm:block"><ThemeSwitcher /></div>
			<UserMenu name={data.me.name} email={data.me.email} />
		</div>
	</header>
	<main class="mx-auto flex w-full max-w-2xl flex-1 flex-col gap-8 px-4 py-8 sm:px-6">
		<nav aria-label="Conta" class="flex gap-1 border-b border-line">
			{#each TABS as tab (tab.id)}
				<a
					href={resolve(tab.id)}
					aria-current={page.route.id === tab.id ? 'page' : undefined}
					class="-mb-px border-b-2 border-transparent px-3 py-2 text-sm font-medium text-fg-muted hover:text-fg aria-[current=page]:border-action aria-[current=page]:text-fg"
				>
					{tab.label}
				</a>
			{/each}
		</nav>
		{@render children()}
		<!-- No celular o seletor não cabe no cabeçalho. -->
		<div class="mt-auto sm:hidden"><ThemeSwitcher /></div>
	</main>
</div>
