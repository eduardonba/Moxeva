<!-- Página de erro com a marca. Não mostra detalhes técnicos. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import Wordmark from '#lib/components/brand/Wordmark.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import { SUSPENDED_MESSAGE } from '#lib/config/messages.js';

	const content = $derived.by(() => {
		if (page.status === 403 && page.error?.message === SUSPENDED_MESSAGE) {
			return {
				title: 'A empresa está suspensa',
				detail: 'Dá para ler e baixar, mas não para mudar.'
			};
		}
		if (page.status === 403) {
			return {
				title: 'Você não tem acesso a esta página',
				detail: 'Sua função nesta empresa não inclui esta página. Peça acesso a quem é Dono.'
			};
		}
		if (page.status === 404) {
			return {
				title: 'Página não encontrada',
				detail: 'O endereço pode ter sido digitado errado ou a página não existe mais.'
			};
		}
		if (page.status === 503) {
			return {
				title: 'Serviço indisponível no momento',
				detail: 'O problema é do nosso lado. Tente de novo em alguns instantes.'
			};
		}
		return {
			title: 'Algo deu errado',
			detail: 'Não foi possível abrir esta página. Tente de novo em alguns instantes.'
		};
	});
	// Tentar de novo só ajuda quando o problema pode passar sozinho.
	const canRetry = $derived(page.status !== 403 && page.status !== 404);
</script>

<svelte:head>
	<title>{pageTitle(content.title)}</title>
</svelte:head>

<main class="mx-auto flex min-h-dvh max-w-md flex-col justify-center gap-6 px-6 py-12">
	<p class="text-lg"><Wordmark /></p>
	<div class="flex flex-col gap-2">
		<h1 class="text-2xl font-semibold">{content.title}</h1>
		<p class="text-sm text-fg-muted">{content.detail}</p>
	</div>
	<div class="flex flex-wrap gap-3">
		{#if canRetry}
			<!-- Recarrega o mesmo endereço; funciona sem JavaScript. -->
			<Button href={page.url.pathname + page.url.search} variant="primary" data-sveltekit-reload>
				Tentar de novo
			</Button>
		{/if}
		<Button href={resolve('/')}>Ir para a página inicial</Button>
	</div>
</main>
