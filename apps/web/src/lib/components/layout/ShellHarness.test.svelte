<!-- Só para testes: AppShell com navegação de exemplo. -->
<script lang="ts">
	import House from 'phosphor-svelte/lib/House';
	import Users from 'phosphor-svelte/lib/Users';
	import { AppShell, PageHeader, type NavSection } from './index.js';

	let { currentPath, title = 'Clientes' }: { currentPath: string; title?: string } = $props();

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
	<PageHeader {title} description="Pessoas e empresas atendidas" />
</AppShell>
