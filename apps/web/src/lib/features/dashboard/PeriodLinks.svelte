<!-- Período do painel. São links: o endereço guarda a escolha, e funciona sem JavaScript. -->
<script lang="ts">
	import { buttonVariants } from '#lib/components/ui/button/variants.js';
	import { cn } from '#lib/utils/cn.js';
	import { PERIODS, periodHref, type Period } from './dashboard.js';

	let {
		address,
		period
	}: {
		/** Endereço do Início, já resolvido (resolve() de $app/paths). */
		address: string;
		period: Period;
	} = $props();
</script>

<nav aria-label="Período">
	<ul class="flex flex-wrap gap-1">
		{#each PERIODS as { value, label } (value)}
			<li>
				<!-- eslint-disable svelte/no-navigation-without-resolve -- address vem resolvido do chamador -->
				<a
					href={periodHref(address, value)}
					data-sveltekit-noscroll
					aria-current={value === period ? 'true' : undefined}
					class={cn(
						buttonVariants({ variant: 'ghost', size: 'sm' }),
						'border border-transparent',
						value === period && 'border-line-input bg-surface'
					)}
				>
					{label}
				</a>
				<!-- eslint-enable svelte/no-navigation-without-resolve -->
			</li>
		{/each}
	</ul>
</nav>
