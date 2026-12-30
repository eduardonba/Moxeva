<!-- A logo da empresa: a de agora, como trocar e como remover. Funciona sem JavaScript. -->
<script lang="ts">
	import { fromAction } from 'svelte/attachments';
	import { enhance, type ActionResult, type SubmitFunction } from '$app/forms';
	import type { components } from '#lib/api/schema.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { ConfirmForm, ConfirmQuestion } from '#lib/components/ui/confirm-form/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import { announce } from '#lib/utils/announce.js';
	import type { Notice } from '#lib/utils/api-form.js';
	import { checkLogo, logoUrl } from './logo.js';

	let {
		tenant,
		address,
		notice,
		confirming = false
	}: {
		tenant: Pick<components['schemas']['TenantDetails'], 'slug' | 'name' | 'logo_updated_at'>;
		/** Endereço desta página, já resolvido (resolve() de $app/paths). */
		address: string;
		/** Resposta do servidor ao último envio. */
		notice?: Notice;
		/** Se a pessoa apertou "Remover" antes de o JavaScript carregar. */
		confirming?: boolean;
	} = $props();

	const REMOVAL = {
		action: '?/remover-logo',
		title: 'Remover a logo?',
		description: 'Ela sai de todas as propostas e dos PDFs, inclusive das já enviadas.',
		confirmLabel: 'Remover logo'
	} as const;

	const current = $derived(logoUrl(tenant));

	let input = $state<HTMLInputElement>();
	let pending = $state(false);
	/** O que há de errado com o arquivo escolhido. Vazio esconde também a recusa do servidor. */
	let refusal = $derived(notice?.kind === 'error' ? notice.text : undefined);

	const onsubmit: SubmitFunction = ({ cancel }) => {
		if (pending) return cancel();
		refusal = checkLogo(input?.files?.[0]);
		if (refusal) {
			input?.focus();
			return cancel();
		}
		pending = true;
		return async ({ result, update }) => {
			await update({ reset: result.type === 'success', refreshAll: result.type !== 'error' });
			pending = false;
			if (result.type === 'failure') input?.focus();
			announce(result, input);
		};
	};
	const submit = fromAction<HTMLFormElement, SubmitFunction>(enhance, () => onsubmit);
</script>

<section aria-labelledby="logo" class="flex max-w-2xl flex-col gap-4 border-t border-line pt-8">
	<h2 id="logo" class="font-semibold">Logo</h2>
	<FormAlert message={notice?.kind === 'success' ? notice : undefined} />
	{#if current && confirming}
		<ConfirmQuestion
			{...REMOVAL}
			cancelHref={address}
			onresult={(result: ActionResult) => announce(result, input)}
		/>
	{/if}
	{#if current}
		<div class="flex flex-wrap items-center gap-4">
			<!-- Sempre clara, como a folha da proposta e o PDF. -->
			<div data-theme="light" class="rounded-md border border-line bg-surface p-4">
				<img
					src={current}
					alt="Logo de {tenant.name}"
					class="max-h-16 max-w-48 object-contain object-left"
				/>
			</div>
			<ConfirmForm
				{...REMOVAL}
				label="Remover"
				onresult={(result: ActionResult) => announce(result, input)}
			/>
		</div>
	{:else}
		<p class="text-sm text-fg-muted">Nenhuma logo ainda.</p>
	{/if}
	<form
		method="POST"
		action="?/logo"
		enctype="multipart/form-data"
		{@attach submit}
		class="flex flex-col items-start gap-4"
	>
		<Field
			label="Escolher imagem"
			description="PNG ou JPEG, até 1 MB. Aparece nas propostas e nos PDFs, inclusive nas já enviadas."
			error={refusal}
		>
			{#snippet children(control)}
				<input
					{...control}
					bind:this={input}
					type="file"
					name="logo"
					accept="image/png,image/jpeg"
					onchange={() => {
						const file = input?.files?.[0];
						refusal = file && checkLogo(file);
					}}
					class="max-w-full rounded-md text-sm file:me-3 file:h-9 file:cursor-pointer file:rounded-md file:border file:border-solid file:border-line-input file:bg-surface file:px-4 file:font-medium file:text-fg focus-visible:outline-2 focus-visible:outline-focus aria-invalid:file:border-danger"
				/>
			{/snippet}
		</Field>
		<Button type="submit" loading={pending}>Enviar imagem</Button>
	</form>
</section>
