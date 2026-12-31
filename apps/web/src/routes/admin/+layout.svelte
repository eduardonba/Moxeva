<!--
  Administração do Moxeva. Nada carrega antes do clique: abrir a página de uma empresa fica
  registrado, e passar o mouse no link não é abrir.
-->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import ThemeSwitcher from '#lib/components/theme/ThemeSwitcher.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();

	const TABS = [
		{ id: '/admin', label: 'Empresas' },
		{ id: '/admin/registros', label: 'Registros' }
	] as const;
</script>

<div data-sveltekit-preload-data="false" class="flex min-h-dvh flex-col">
	<header class="border-b border-line bg-surface">
		<div
			class="mx-auto flex w-full max-w-6xl flex-wrap items-center justify-between gap-3 px-4 py-3 sm:px-6"
		>
			<div class="flex min-w-0 flex-col">
				<p class="font-semibold">Administração do Moxeva</p>
				<p class="truncate text-sm text-fg-muted">{data.admin.email}</p>
			</div>
			<div class="flex flex-wrap items-center gap-3">
				<ThemeSwitcher />
				{#if data.admin.open}
					<!-- Envio comum, sem JavaScript: a página inteira recarrega e nada da administração fica. -->
					<form method="POST" action="{resolve('/admin/entrar')}?/sair">
						<Button type="submit" size="sm">Sair da administração</Button>
					</form>
				{/if}
			</div>
		</div>
		{#if data.admin.open}
			<nav aria-label="Administração" class="mx-auto flex w-full max-w-6xl gap-1 px-1 sm:px-3">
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
		{/if}
	</header>
	<main class="mx-auto flex w-full max-w-6xl min-w-0 flex-1 flex-col gap-6 px-4 py-6 sm:px-6">
		{@render children()}
	</main>
</div>
