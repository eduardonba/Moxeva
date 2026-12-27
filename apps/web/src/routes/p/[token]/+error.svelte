<!--
  O link não abre. Inventado, trocado, cancelado ou substituído dão a mesma tela, para ela não
  contar nada sobre a proposta.
-->
<script lang="ts">
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';

	const gone = $derived(page.status === 404);
	const title = $derived(gone ? 'Este link não vale mais' : 'A proposta não abriu');
</script>

<svelte:head>
	<title>{title}</title>
	<meta name="robots" content="noindex, nofollow" />
</svelte:head>

<main class="mx-auto flex min-h-dvh max-w-md flex-col justify-center gap-6 px-6 py-12">
	<div class="flex flex-col gap-2">
		<h1 class="text-2xl font-semibold">{title}</h1>
		<p class="text-sm text-fg-muted">{page.error?.message}</p>
	</div>
	{#if !gone}
		<!-- Recarrega o mesmo endereço; funciona sem JavaScript. -->
		<Button href={page.url.pathname} variant="primary" class="self-start" data-sveltekit-reload>
			Tentar de novo
		</Button>
	{/if}
</main>
