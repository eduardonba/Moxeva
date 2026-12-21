<!--
  Página inicial provisória: marca, estado da API e as cores principais do Design System.
  As telas do produto (login, painel) chegam nas Etapas 4 e 5.
-->
<script lang="ts">
	import Wordmark from '#lib/components/brand/Wordmark.svelte';
	import ThemeSwitcher from '#lib/components/theme/ThemeSwitcher.svelte';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { BRAND } from '#lib/config/brand.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const available = $derived(data.apiStatus === 'disponivel');

	const SWATCHES = [
		{ label: 'Ação', class: 'bg-action' },
		{ label: 'Apoio', class: 'bg-selected-marker' },
		{ label: 'Seleção', class: 'bg-selected' },
		{ label: 'Superfície', class: 'bg-surface' },
		{ label: 'Texto', class: 'bg-fg' }
	] as const;
</script>

<main class="mx-auto flex min-h-dvh max-w-xl flex-col justify-center gap-8 px-6 py-12">
	<header class="flex flex-col gap-1">
		<h1 class="text-3xl"><Wordmark /></h1>
		<p class="text-fg-muted">{BRAND.tagline}</p>
	</header>

	<p class="text-sm text-fg-muted">
		Fundação técnica e Design System prontos. As telas do produto chegam nas próximas etapas.
	</p>

	<dl class="flex flex-col gap-3 rounded-lg border border-line bg-surface p-4 text-sm">
		<div class="flex items-center justify-between gap-4">
			<dt class="text-fg-muted">Estado da API</dt>
			<dd>
				<Badge data-testid="api-status" variant={available ? 'success' : 'danger'}>
					{available ? 'Disponível' : 'Indisponível'}
				</Badge>
			</dd>
		</div>
		<div class="flex items-center justify-between gap-4">
			<dt class="text-fg-muted">Tema</dt>
			<dd><ThemeSwitcher /></dd>
		</div>
	</dl>

	<section aria-labelledby="cores" class="flex flex-col gap-3">
		<h2 id="cores" class="text-sm font-medium text-fg">Cores principais</h2>
		<ul class="grid grid-cols-5 gap-2">
			{#each SWATCHES as swatch (swatch.label)}
				<li class="flex flex-col gap-1.5">
					<span class={['h-10 rounded-md border border-line', swatch.class]} aria-hidden="true"
					></span>
					<span class="text-xs text-fg-muted">{swatch.label}</span>
				</li>
			{/each}
		</ul>
	</section>
</main>
