<!-- Só para testes. -->
<script lang="ts">
	import Users from 'phosphor-svelte/lib/Users';
	import { Button } from '#lib/components/ui/button/index.js';
	import { EmptyState } from './index.js';

	let { withAction = false }: { withAction?: boolean } = $props();
</script>

{#if withAction}
	<EmptyState icon={Users} title="Nenhum cliente ainda" description="Cadastre o primeiro cliente.">
		{#snippet action()}<Button variant="primary">Novo cliente</Button>{/snippet}
	</EmptyState>
{:else}
	<EmptyState
		icon={Users}
		title="Nenhum cliente ainda"
		description="Cadastre o primeiro cliente."
	/>
{/if}
