<!-- O link que a empresa manda ao cliente. Só para quem pode enviar propostas. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { ConfirmForm } from '#lib/components/ui/confirm-form/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import type { Notice } from '#lib/utils/api-form.js';
	import { REPLACE_LINK } from './questions.js';

	let {
		link,
		notice,
		onresult
	}: {
		/** Sem endereço, `message` diz por que ele não pode ser copiado. */
		link: { url?: string; message?: string };
		/** O link acabou de ser gerado ou trocado, ou não deu para trocar. */
		notice?: Notice;
		onresult: (result: ActionResult) => void;
	} = $props();

	let field = $state<HTMLInputElement | null>(null);
	/** O endereço que foi para a área de transferência. Trocado o link, já não é o da tela. */
	let copied = $state<string>();
	let failed = $state(false);

	const selectAll = () => field?.select();

	async function copy() {
		const { url } = link;
		if (!url) return;
		failed = false;
		copied = undefined;
		try {
			await navigator.clipboard.writeText(url);
			copied = url;
		} catch {
			failed = true;
			field?.focus();
			selectAll();
		}
	}
	const done = $derived(link.url !== undefined && copied === link.url);
</script>

<section
	aria-label="Link para o cliente"
	class="flex max-w-3xl flex-col gap-3 rounded-md border border-line p-4"
>
	{#if notice}
		<Alert.Root variant={notice.kind === 'success' ? 'success' : 'danger'}>
			<Alert.Description>{notice.text}</Alert.Description>
		</Alert.Root>
	{/if}
	{#if link.url}
		<div class="flex flex-wrap items-end gap-3">
			<div class="min-w-0 grow basis-60">
				<Field label="Link da proposta">
					{#snippet children(control)}
						<Input {...control} bind:ref={field} value={link.url} readonly onfocus={selectAll} />
					{/snippet}
				</Field>
			</div>
			<Button variant="primary" onclick={copy}>
				{done ? 'Copiado' : 'Copiar link'}
			</Button>
		</div>
		<p role="status" class={failed ? 'text-xs text-fg-muted' : 'sr-only'}>
			{#if failed}
				Não deu para copiar. O link está selecionado: copie-o você.
			{:else if done}
				Link copiado.
			{/if}
		</p>
	{:else}
		<p class="text-sm">{link.message}</p>
	{/if}
	<ConfirmForm {...REPLACE_LINK} label="Trocar link" size="sm" {onresult} />
</section>
