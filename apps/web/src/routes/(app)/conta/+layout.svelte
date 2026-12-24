<!-- Área da conta, fora de qualquer empresa. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import AccountShell from '#lib/features/account/AccountShell.svelte';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();

	const TABS = [
		{ id: '/(app)/conta', label: 'Minha conta' },
		{ id: '/(app)/conta/seguranca', label: 'Segurança' }
	] as const;
</script>

<AccountShell name={data.me.name} email={data.me.email}>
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
</AccountShell>
