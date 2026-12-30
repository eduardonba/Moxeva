<!-- O que aconteceu de mais novo na empresa. Cada linha leva à proposta ou ao orçamento. -->
<script lang="ts">
	import { formatDateTime } from '#lib/utils/format.js';
	import { activityText, type Activity } from './dashboard.js';

	let {
		activities,
		href
	}: {
		activities: Activity[];
		/** Endereço já resolvido (resolve() de $app/paths) de onde aconteceu. */
		href: (activity: Activity) => string;
	} = $props();
</script>

{#if activities.length}
	<section aria-labelledby="atividades" class="flex max-w-3xl flex-col gap-3">
		<h2 id="atividades" class="font-semibold">Atividades recentes</h2>
		<ol class="flex flex-col gap-3 text-sm">
			<!-- Pela posição: nada na lista tem estado, e a mesma proposta aparece mais de uma vez. -->
			{#each activities as activity, position (position)}
				<li class="flex flex-col items-start gap-0.5">
					<!-- eslint-disable svelte/no-navigation-without-resolve -- href vem resolvido do chamador -->
					<a href={href(activity)} class="wrap-anywhere hover:underline">
						{activityText(activity)}
					</a>
					<!-- eslint-enable svelte/no-navigation-without-resolve -->
					<time datetime={activity.at} class="text-xs text-fg-muted tabular-nums">
						{formatDateTime(activity.at)}
					</time>
				</li>
			{/each}
		</ol>
	</section>
{/if}
