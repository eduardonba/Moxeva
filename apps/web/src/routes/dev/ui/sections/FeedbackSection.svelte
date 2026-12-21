<script lang="ts">
	import Users from 'phosphor-svelte/lib/Users';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { EmptyState } from '#lib/components/ui/empty-state/index.js';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { toast } from '#lib/components/ui/sonner/index.js';
	import CatalogSection from './CatalogSection.svelte';
	import Group from './Group.svelte';
</script>

<CatalogSection
	id="retorno"
	title="Retorno"
	description="Alertas, avisos rápidos, carregamento e estado vazio."
>
	<Group title="Alertas">
		<div class="grid w-full gap-3 sm:grid-cols-2">
			<Alert.Root variant="info">
				<Alert.Title>Link compartilhado</Alert.Title>
				<Alert.Description>O cliente pode ver a proposta até 30/01.</Alert.Description>
			</Alert.Root>
			<Alert.Root variant="success">
				<Alert.Title>Proposta aprovada</Alert.Title>
				<Alert.Description>O cliente aprovou hoje às 14h.</Alert.Description>
			</Alert.Root>
			<Alert.Root variant="warning">
				<Alert.Title>Expira em breve</Alert.Title>
				<Alert.Description>Faltam 2 dias para o link expirar.</Alert.Description>
			</Alert.Root>
			<Alert.Root variant="danger">
				<Alert.Title>Não foi possível salvar</Alert.Title>
				<Alert.Description>Verifique a conexão e tente de novo.</Alert.Description>
			</Alert.Root>
		</div>
	</Group>
	<Group title="Aviso rápido">
		<Button onclick={() => toast.success('Proposta enviada')}>Mostrar toast</Button>
		<Button onclick={() => toast.error('Falha ao gerar o PDF')}>Mostrar erro</Button>
	</Group>
	<Group title="Carregando">
		<div class="flex w-full max-w-sm flex-col gap-2">
			<Skeleton class="h-4 w-1/2" />
			<Skeleton class="h-4 w-full" />
			<Skeleton class="h-4 w-3/4" />
		</div>
	</Group>
	<Group title="Estado vazio">
		<div class="w-full rounded-lg border border-line">
			<EmptyState
				icon={Users}
				title="Nenhum cliente ainda"
				description="Cadastre o primeiro cliente para criar orçamentos e propostas."
			>
				{#snippet action()}<Button variant="primary">Novo cliente</Button>{/snippet}
			</EmptyState>
		</div>
	</Group>
</CatalogSection>
