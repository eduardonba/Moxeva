<!-- Status de proposta: ponto colorido (decorativo) + rótulo. A cor nunca é o único sinal. -->
<script lang="ts">
	import { PROPOSAL_STATUS_LABEL, type ProposalStatus } from '#lib/features/proposals/status.js';
	import { cn } from '#lib/utils/cn.js';

	let { status, class: className }: { status: ProposalStatus; class?: string } = $props();

	const DOT: Record<ProposalStatus, string> = {
		draft: 'bg-status-draft',
		sent: 'bg-status-sent',
		viewed: 'bg-status-viewed',
		approved: 'bg-status-approved',
		rejected: 'bg-status-rejected',
		expired: 'bg-status-expired',
		canceled: 'bg-status-canceled'
	};
	const TEXT: Record<ProposalStatus, string> = {
		draft: 'text-status-draft',
		sent: 'text-status-sent',
		viewed: 'text-status-viewed',
		approved: 'text-status-approved',
		rejected: 'text-status-rejected',
		expired: 'text-status-expired',
		canceled: 'text-status-canceled'
	};
</script>

<span class={cn('inline-flex items-center gap-1.5 text-xs font-medium', TEXT[status], className)}>
	<span class={cn('size-1.5 rounded-full', DOT[status])} aria-hidden="true"></span>
	{PROPOSAL_STATUS_LABEL[status]}
</span>
