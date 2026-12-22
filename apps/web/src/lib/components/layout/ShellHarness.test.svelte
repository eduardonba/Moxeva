<!-- Só para testes: AppShell com navegação de exemplo. -->
<script lang="ts">
	import House from 'phosphor-svelte/lib/House';
	import Users from 'phosphor-svelte/lib/Users';
	import { AppShell, PageHeader, type NavSection } from './index.js';

	let {
		currentPath,
		title = 'Clientes',
		company = 'Ateliê Lume'
	}: { currentPath: string; title?: string; company?: string } = $props();

	const nav: NavSection[] = [
		{
			items: [
				{ label: 'Início', href: '/t/x', icon: House },
				{ label: 'Clientes', href: '/t/x/clientes', icon: Users }
			]
		}
	];
</script>

<AppShell {nav} {currentPath}>
	{#snippet tenant()}<span class="truncate" data-testid="company">{company}</span>{/snippet}
	{#snippet user()}<span data-testid="user">AC</span>{/snippet}
	<PageHeader {title} description="Pessoas e empresas atendidas" />
</AppShell>
