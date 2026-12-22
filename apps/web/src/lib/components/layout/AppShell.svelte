<!--
  Estrutura da área logada.
  < 768 px: menu num Sheet à esquerda, aberto pelo Header. 768–1023 px: barra de 64 px só com
  ícones. ≥ 1024 px: barra fixa de 240 px.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import ThemeSwitcher from '#lib/components/theme/ThemeSwitcher.svelte';
	import * as Sheet from '#lib/components/ui/sheet/index.js';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import Header from './Header.svelte';
	import type { NavSection } from './nav.js';
	import Sidebar from './Sidebar.svelte';

	let {
		nav,
		currentPath,
		tenant,
		user,
		children
	}: {
		nav: NavSection[];
		currentPath: string;
		tenant?: Snippet;
		user?: Snippet;
		children: Snippet;
	} = $props();

	let menuOpen = $state(false);
</script>

<Tooltip.Provider delayDuration={300}>
	<div class="flex h-dvh flex-col bg-bg">
		<Header onOpenMenu={() => (menuOpen = true)} {tenant} {user} />
		<div class="flex min-h-0 flex-1">
			<aside
				class="hidden w-16 shrink-0 overflow-y-auto border-r border-line bg-surface p-2 md:block lg:w-60 lg:p-3"
			>
				<Sidebar {nav} {currentPath} collapsible />
			</aside>
			<main class="min-w-0 flex-1 overflow-y-auto">
				<div class="mx-auto flex w-full max-w-6xl min-w-0 flex-col gap-6 px-4 py-6 sm:px-6">
					{@render children()}
				</div>
			</main>
		</div>
	</div>

	<Sheet.Root bind:open={menuOpen}>
		<Sheet.Content side="left">
			<Sheet.Title>Menu</Sheet.Title>
			<Sidebar {nav} {currentPath} onNavigate={() => (menuOpen = false)} />
			<div class="mt-auto sm:hidden"><ThemeSwitcher /></div>
		</Sheet.Content>
	</Sheet.Root>
</Tooltip.Provider>
