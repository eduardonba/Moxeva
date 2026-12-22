<!--
  Barra superior: menu (celular), marca, seletor de empresa, tema e usuário.
  Nome de empresa longo é cortado com reticências. Abaixo de 640 px o tema fica no menu (AppShell).
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import List from 'phosphor-svelte/lib/List';
	import Wordmark from '#lib/components/brand/Wordmark.svelte';
	import ThemeSwitcher from '#lib/components/theme/ThemeSwitcher.svelte';
	import { Icon } from '#lib/components/ui/icon/index.js';

	let { onOpenMenu, tenant, user }: { onOpenMenu?: () => void; tenant?: Snippet; user?: Snippet } =
		$props();
</script>

<header class="flex h-14 shrink-0 items-center gap-3 border-b border-line bg-surface px-4">
	<button
		type="button"
		class="inline-flex size-9 items-center justify-center rounded-md text-fg-muted hover:bg-selected hover:text-fg md:hidden"
		onclick={() => onOpenMenu?.()}
	>
		<Icon icon={List} size="md" label="Abrir menu" />
	</button>
	<Wordmark />
	<div class="flex min-w-0 flex-1 items-center *:min-w-0 *:truncate">{@render tenant?.()}</div>
	<div class="hidden sm:block"><ThemeSwitcher /></div>
	{@render user?.()}
</header>
