<!--
  Catálogo do Design System (só em dev ou com UI_CATALOG=enabled). Cada componente aparece
  nos seus estados; seções com dados de exemplo têm o rótulo "Exemplo".
-->
<script lang="ts">
	import Wordmark from '#lib/components/brand/Wordmark.svelte';
	import ThemeSwitcher from '#lib/components/theme/ThemeSwitcher.svelte';
	import ChartSection from './sections/ChartSection.svelte';
	import ChoiceSection from './sections/ChoiceSection.svelte';
	import DataSection from './sections/DataSection.svelte';
	import FeedbackSection from './sections/FeedbackSection.svelte';
	import FormSection from './sections/FormSection.svelte';
	import LayoutSection from './sections/LayoutSection.svelte';
	import OverlaySection from './sections/OverlaySection.svelte';
</script>

<div class="min-h-dvh bg-bg">
	<header
		class="sticky top-0 z-10 flex h-14 items-center justify-between gap-3 border-b border-line bg-surface px-4 sm:px-6"
	>
		<Wordmark />
		<ThemeSwitcher />
	</header>
	<main class="mx-auto flex max-w-5xl flex-col gap-10 px-4 py-10 sm:px-6">
		<div class="flex flex-col gap-2">
			<h1 class="text-2xl font-semibold tracking-tight text-fg">Catálogo de componentes</h1>
			<p class="max-w-prose text-sm text-fg-muted">
				Todos os componentes do Design System nos seus estados. Página interna de desenvolvimento;
				não existe no build de produção.
			</p>
		</div>
		<FormSection />
		<ChoiceSection />
		<OverlaySection />
		<DataSection />
		<FeedbackSection />
		<ChartSection />
		<LayoutSection />
	</main>
</div>
