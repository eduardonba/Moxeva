<!--
  Edição de um orçamento, com os totais ao lado. Só existe no navegador: sem JavaScript, a página
  mostra o `BudgetView`. Lê `budget` ao nascer, para recarregar a página não apagar o que está
  sendo digitado; ao trocar de orçamento, quem usa precisa recriar o componente.
-->
<script lang="ts">
	import { onDestroy, tick } from 'svelte';
	import { beforeNavigate, goto } from '$app/navigation';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import RecordAlert from '#lib/features/records/RecordAlert.svelte';
	import { MAX_ITEMS } from '#lib/schemas/budget.js';
	import { reveal } from '#lib/utils/reveal.js';
	import { isPast, type BudgetDetails } from './budget.js';
	import BudgetTotals from './BudgetTotals.svelte';
	import CatalogPicker from './CatalogPicker.svelte';
	import CustomerPicker from './CustomerPicker.svelte';
	import DiscountFields from './DiscountFields.svelte';
	import { createEditor } from './editor.svelte.js';
	import ItemRow from './ItemRow.svelte';
	import LeaveDialog from './LeaveDialog.svelte';

	let {
		budget,
		slug,
		owner,
		signInHref,
		dirty = $bindable(false),
		onsaved,
		onreview
	}: {
		budget: BudgetDetails;
		slug: string;
		/** E-mail da conta. O que ficou por salvar só volta para ela. */
		owner: string;
		/** Endereço já resolvido (resolve() de $app/paths) para entrar e voltar a esta página. */
		signInHref: string;
		dirty?: boolean;
		onsaved: () => void;
		/** Uma proposta foi aprovada: carrega o conteúdo aprovado no lugar deste. */
		onreview?: () => Promise<void>;
	} = $props();

	// svelte-ignore state_referenced_locally
	const editor = createEditor(budget, owner, { slug, onsaved: () => onsaved() });
	onDestroy(editor.destroy);
	$effect(() => {
		dirty = editor.dirty;
	});

	async function review() {
		await onreview?.();
		editor.discard();
	}

	let root: HTMLFormElement;
	$effect(() => {
		const target = editor.focus;
		if (!target) return;
		const name = `${target.key ?? 'top'}.${target.field}`;
		void tick().then(() =>
			root.querySelector<HTMLElement>(`[data-focus="${CSS.escape(name)}"]`)?.focus()
		);
	});

	const past = $derived(isPast(editor.form.valid_until, Date.now()));

	// ---- Sair com mudanças por salvar ----

	let leaving = $state(false);
	let destination: URL | undefined;

	beforeNavigate(({ type, from, to, cancel }) => {
		if (!editor.dirty) return;
		if (type === 'leave') return cancel();
		// O que o próprio site decide, como voltar à lista depois de excluir, não pergunta.
		if (type !== 'link' && type !== 'popstate') return;
		if (!to || to.url.pathname === from?.url.pathname) return;
		if (to.url.pathname === new URL(signInHref, to.url).pathname) return;
		cancel();
		destination = to.url;
		leaving = true;
	});

	function leave() {
		leaving = false;
		// eslint-disable-next-line svelte/no-navigation-without-resolve
		if (destination) void goto(destination);
	}

	const sectionTitle = 'font-semibold';
</script>

<form
	bind:this={root}
	novalidate
	autocomplete="off"
	onsubmit={(event) => {
		event.preventDefault();
		void editor.save();
	}}
	class="flex flex-col gap-6"
>
	{#if editor.message?.kind === 'signed-out'}
		<Alert.Root variant="danger" class="scroll-m-4" {@attach reveal}>
			<Alert.Description>
				Sua sessão terminou, e nada foi salvo agora. O que você digitou continua nesta aba.
				<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
				<a href={signInHref} class="font-medium underline underline-offset-2">Entrar de novo</a>
			</Alert.Description>
		</Alert.Root>
	{:else if editor.message?.kind === 'approved'}
		{#key editor.message}
			<Alert.Root variant="danger" class="scroll-m-4" {@attach reveal}>
				<Alert.Description>
					{editor.message.text} O que você digitou continua aqui, sem salvar.
				</Alert.Description>
				<Button size="sm" class="mt-2 self-start" onclick={review}>Ver o conteúdo aprovado</Button>
			</Alert.Root>
		{/key}
	{:else}
		<RecordAlert message={editor.message} subject="este orçamento" href={() => ''} />
	{/if}
	{#if editor.recovered}
		<Alert.Root variant="info">
			<Alert.Description>Recuperamos o que você não tinha salvado.</Alert.Description>
			<Button size="sm" class="mt-2" onclick={editor.discard}>Descartar</Button>
		</Alert.Root>
	{/if}

	<div class="grid items-start gap-8 lg:grid-cols-[minmax(0,1fr)_18rem]">
		<div class="flex min-w-0 flex-col gap-8">
			<div class="grid gap-4 sm:grid-cols-6">
				<div class="min-w-0 sm:col-span-6">
					<Field label="Título" required error={editor.error('title')}>
						{#snippet children(control)}
							<Input {...control} data-focus="top.title" bind:value={editor.form.title} />
						{/snippet}
					</Field>
				</div>
				<div class="min-w-0 sm:col-span-4">
					{#if editor.customerLocked}
						<div class="flex flex-col gap-1.5 text-sm">
							<p class="font-medium">Cliente</p>
							<p class="py-2 wrap-anywhere">{editor.customer}</p>
							<p class="text-xs text-fg-muted">O cliente não muda depois do primeiro envio.</p>
						</div>
					{:else}
						<Field label="Cliente" required error={editor.error('customer_id')}>
							{#snippet children(control)}
								<CustomerPicker
									{...control}
									{slug}
									data-focus="top.customer_id"
									selected={editor.customer}
									onselect={editor.chooseCustomer}
								/>
							{/snippet}
						</Field>
					{/if}
				</div>
				<div class="min-w-0 sm:col-span-2">
					<Field
						label="Validade"
						description={past ? 'Esta data já passou.' : undefined}
						error={editor.error('valid_until')}
					>
						{#snippet children(control)}
							<Input
								{...control}
								type="date"
								data-focus="top.valid_until"
								bind:value={editor.form.valid_until}
							/>
						{/snippet}
					</Field>
				</div>
			</div>

			<section aria-labelledby="itens" class="flex min-w-0 flex-col">
				<h2 id="itens" class={[sectionTitle, 'mb-3']}>Itens</h2>
				<ol>
					{#each editor.rows as row, index (row.key)}
						<ItemRow
							{editor}
							bind:row={editor.rows[index]}
							position={index + 1}
							last={index === editor.rows.length - 1}
						/>
					{/each}
				</ol>
				<p role="status" class="sr-only">{editor.announcement}</p>
				<div class="flex flex-wrap items-end gap-3 border-t border-line pt-4">
					{#if editor.full}
						<p class="text-sm text-fg-muted">
							Um orçamento tem no máximo {MAX_ITEMS} itens. Para adicionar outro, remova algum.
						</p>
					{:else}
						<div class="min-w-0 grow basis-60">
							<Field label="Adicionar do catálogo">
								{#snippet children(control)}
									<CatalogPicker {...control} {slug} onselect={editor.add} />
								{/snippet}
							</Field>
						</div>
						<Button data-focus="top.add" onclick={() => editor.add()}>Adicionar item avulso</Button>
					{/if}
				</div>
			</section>

			<Field
				label="Observações"
				description="Vão aparecer no PDF do orçamento."
				error={editor.error('notes')}
			>
				{#snippet children(control)}
					<Textarea {...control} rows={4} data-focus="top.notes" bind:value={editor.form.notes} />
				{/snippet}
			</Field>
		</div>

		<section
			aria-label="Total e salvar"
			class="flex flex-col gap-4 rounded-md border border-line p-4 lg:sticky lg:top-6"
		>
			<DiscountFields
				label="Desconto geral"
				bind:kind={editor.form.discount_kind}
				bind:value={editor.form.discount_value}
				error={editor.error('discount')}
				focusName="top.discount"
			/>
			<BudgetTotals {...editor.totals} />
			<Button type="submit" variant="primary" loading={editor.saving} disabled={!editor.dirty}>
				Salvar
			</Button>
			<p role="status" class="text-xs text-fg-muted">
				{editor.dirty ? 'Há mudanças por salvar.' : 'Tudo salvo.'}
			</p>
		</section>
	</div>
</form>

<LeaveDialog bind:open={leaving} onleave={leave} />
