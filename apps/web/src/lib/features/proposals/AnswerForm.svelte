<!-- O cliente respondeu por outro meio, e alguém da empresa registra. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { Button } from '#lib/components/ui/button/index.js';
	import { ConfirmForm } from '#lib/components/ui/confirm-form/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { answerQuestion, type AnswerFields } from './questions.js';

	let { onresult }: { onresult: (result: ActionResult) => void } = $props();

	let decision = $state<AnswerFields['decision']>('approved');
	const choose = (values: Record<string, string>) => {
		decision = values.decision === 'rejected' ? 'rejected' : 'approved';
	};
	// Os campos vão no próprio formulário.
	const question = $derived({ ...answerQuestion({ decision, note: '' }), fields: {} });
</script>

<section aria-labelledby="registrar" class="flex max-w-3xl flex-col gap-3">
	<h2 id="registrar" class="font-semibold">Registrar resposta</h2>
	<p class="text-sm text-fg-muted">
		Use quando o cliente respondeu por telefone, mensagem ou pessoalmente.
	</p>
	<ConfirmForm {...question} onask={choose} {onresult}>
		<div class="flex flex-col gap-3">
			<Field label="Observação" description="Só a equipe vê.">
				{#snippet children(control)}
					<Textarea {...control} name="note" rows={2} maxlength={1000} />
				{/snippet}
			</Field>
			<div class="flex flex-wrap gap-3">
				<Button type="submit" name="decision" value="approved">Marcar como aprovada</Button>
				<Button type="submit" name="decision" value="rejected">Marcar como recusada</Button>
			</div>
		</div>
	</ConfirmForm>
</section>
