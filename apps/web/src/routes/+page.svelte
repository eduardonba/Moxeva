<!-- Página inicial. Só promete o que já existe; a apresentação do produto vem com os módulos. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import Wordmark from '#lib/components/brand/Wordmark.svelte';
	import ThemeSwitcher from '#lib/components/theme/ThemeSwitcher.svelte';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { BRAND } from '#lib/config/brand.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const available = $derived(data.apiStatus === 'disponivel');
</script>

<div class="mx-auto flex min-h-dvh max-w-xl flex-col px-6">
	<main class="flex flex-1 flex-col justify-center gap-8 py-12">
		<header class="flex flex-col gap-2">
			<h1><Wordmark size="lg" /></h1>
			<p class="text-lg text-fg-muted">{BRAND.tagline}</p>
		</header>
		<p class="text-fg-muted">
			Clientes, orçamentos e propostas num lugar só, para autônomos e pequenas empresas. O Moxeva
			está em desenvolvimento: por enquanto, você pode criar a sua conta e a sua empresa.
		</p>
		<div class="flex flex-wrap gap-3">
			{#if data.home}
				<Button href={data.home.path} variant="primary">
					{data.home.isNew ? 'Criar minha empresa' : 'Ir para minha empresa'}
				</Button>
			{:else}
				<Button href={resolve('/(auth)/cadastro')} variant="primary">Criar conta</Button>
				<Button href={resolve('/(auth)/entrar')}>Entrar</Button>
			{/if}
		</div>
	</main>
	<footer class="flex items-center justify-between gap-4 border-t border-line py-4 text-sm">
		<p class="flex items-center gap-2 text-fg-muted">
			Serviço
			<Badge data-testid="api-status" variant={available ? 'success' : 'danger'}>
				{available ? 'Disponível' : 'Indisponível'}
			</Badge>
		</p>
		<ThemeSwitcher />
	</footer>
</div>
