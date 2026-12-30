<!-- Quanto do plano já foi usado. O número está no texto; a barra só reforça. -->
<script lang="ts">
	import { Badge } from '#lib/components/ui/badge/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { levelOf, usageLines, type Level, type Subscription } from './plan.js';

	let { subscription }: { subscription: Subscription } = $props();

	const LEVELS = {
		ok: undefined,
		near: { variant: 'warning', label: 'Perto do limite' },
		full: { variant: 'warning', label: 'No limite' },
		over: { variant: 'danger', label: 'Acima do limite' }
	} as const satisfies Record<Level, unknown>;
	const BAR = {
		ok: 'bg-action',
		near: 'bg-warning-fg',
		full: 'bg-warning-fg',
		over: 'bg-danger-fg'
	} satisfies Record<Level, string>;

	const lines = $derived(
		usageLines(subscription).map((line) => {
			const level = levelOf(line.used, line.max);
			const width = line.max === null ? undefined : Math.min(100, (line.used / line.max) * 100);
			return { ...line, level, badge: LEVELS[level], width };
		})
	);
</script>

<ul class="grid gap-3 lg:grid-cols-3">
	{#each lines as { label, text, level, badge, width } (label)}
		<li class="min-w-0">
			<Card.Root class="flex h-full flex-col gap-2 p-4 text-sm">
				<div class="flex flex-wrap items-center gap-2">
					<h3 class="font-medium">{label}</h3>
					{#if badge}<Badge variant={badge.variant}>{badge.label}</Badge>{/if}
				</div>
				<p>{text}</p>
				{#if level === 'over'}
					<p class="text-fg-muted">Nada foi apagado, mas não dá para acrescentar.</p>
				{/if}
				{#if width !== undefined}
					<div aria-hidden="true" class="mt-auto h-1.5 overflow-hidden rounded-sm bg-line">
						<div class="h-full {BAR[level]}" style:width="{width}%"></div>
					</div>
				{/if}
			</Card.Root>
		</li>
	{/each}
</ul>
