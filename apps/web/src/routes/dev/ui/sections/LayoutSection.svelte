<script lang="ts">
	import { resolve } from '$app/paths';
	import { Breadcrumbs, PageHeader } from '#lib/components/layout/index.js';
	import { Button, buttonVariants } from '#lib/components/ui/button/index.js';
	import CatalogSection from './CatalogSection.svelte';
	import Group from './Group.svelte';
</script>

<CatalogSection
	id="estrutura"
	title="Estrutura"
	description="Trilha, cabeçalho de página e a estrutura completa da área logada."
>
	<Group title="Trilha">
		<Breadcrumbs
			items={[{ label: 'Propostas', href: resolve('/dev/ui') }, { label: 'Reforma da loja' }]}
		/>
	</Group>
	<Group title="Cabeçalho de página">
		<div class="w-full rounded-lg border border-line bg-surface p-4">
			<PageHeader
				title="Reforma completa da loja do centro com fachada, iluminação e mobiliário sob medida"
				description="Título longo é cortado com reticências; o texto completo fica na dica."
			>
				{#snippet actions()}
					<Button>Duplicar</Button>
					<Button variant="primary">Enviar</Button>
				{/snippet}
			</PageHeader>
		</div>
	</Group>
	<Group title="Área logada">
		<a href={resolve('/dev/ui/shell')} class={buttonVariants({ variant: 'secondary' })}>
			Ver a estrutura em tela cheia
		</a>
	</Group>
</CatalogSection>
