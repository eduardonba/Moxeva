<!-- O que aconteceu com a proposta, do mais novo para o mais antigo. Todos da empresa veem. -->
<script lang="ts">
	import { formatDateTime } from '#lib/utils/format.js';
	import { describeProposalEvent, type ProposalDetails } from './proposal.js';

	let { events, answer }: Pick<ProposalDetails, 'events' | 'answer'> = $props();
</script>

{#if events.length}
	<section aria-labelledby="historico" class="flex max-w-3xl flex-col gap-3">
		<h2 id="historico" class="font-semibold">Histórico</h2>
		<ol class="flex flex-col gap-3 text-sm">
			<!-- Pela posição: o histórico só cresce, e nada nele tem estado. -->
			{#each events as event, position (position)}
				<li class="flex flex-col gap-0.5">
					<p class="wrap-anywhere">{describeProposalEvent(event, answer)}</p>
					<time datetime={event.at} class="text-xs text-fg-muted tabular-nums">
						{formatDateTime(event.at)}
					</time>
				</li>
			{/each}
		</ol>
	</section>
{/if}
