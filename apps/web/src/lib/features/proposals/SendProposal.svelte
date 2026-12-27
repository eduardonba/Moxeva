<!-- Gera o link da proposta, e diz o que falta quando ainda não dá. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { ConfirmForm } from '#lib/components/ui/confirm-form/index.js';
	import type { ProposalDetails } from './proposal.js';
	import { sendQuestion } from './questions.js';

	let {
		proposal,
		dirty,
		focusAfter,
		onresult
	}: {
		proposal: ProposalDetails;
		/** Se há mudanças por salvar no rascunho. */
		dirty: boolean;
		focusAfter: () => HTMLElement | undefined;
		onresult: (result: ActionResult) => void;
	} = $props();

	const blocked = $derived.by(() => {
		if (proposal.live?.state === 'approved') {
			return `A versão ${proposal.live.version} já foi aprovada. Para mudar algo, duplique o orçamento.`;
		}
		if (proposal.budget_archived) return 'O orçamento está arquivado. Desarquive-o antes.';
		return dirty ? 'Salve antes de gerar o link.' : undefined;
	});
</script>

<ConfirmForm
	{...sendQuestion(proposal)}
	label="Gerar link"
	variant="primary"
	{blocked}
	{focusAfter}
	{onresult}
/>
