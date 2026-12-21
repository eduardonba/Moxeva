<!-- Página provisória da fundação técnica. A interface real começa na Etapa 3 (Design System). -->
<script lang="ts">
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<svelte:head>
	<title>Gestão comercial</title>
</svelte:head>

<main class="mx-auto flex min-h-dvh max-w-xl flex-col justify-center gap-3 px-6">
	<h1 class="text-2xl font-semibold tracking-tight">Gestão comercial</h1>
	<p class="text-sm text-neutral-600">
		Fundação técnica em construção. A interface do produto começa na etapa de Design System.
	</p>
	<p class="text-sm text-neutral-600" data-testid="api-status">
		API: {data.apiStatus === 'disponivel' ? 'disponível' : 'indisponível'}
	</p>
</main>
