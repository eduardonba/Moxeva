<!--
  A folha da proposta, igual para a empresa e para o cliente. A página do cliente a carrega: só HTML
  e CSS, sem `bits-ui` nem validação. É sempre clara, como um papel.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { components } from '#lib/api/schema.js';
	import { formatDiscount } from '#lib/features/budgets/discount.js';
	import { formatQuantity } from '#lib/utils/decimal.js';
	import { formatCurrency, formatDay } from '#lib/utils/format.js';

	let {
		document: sheet,
		level = 2,
		logo,
		banner
	}: {
		document: components['schemas']['ProposalDocument'];
		/** Nível do título. Na página do cliente ele é o principal. */
		level?: 1 | 2 | 3;
		/** Endereço da logo da empresa, se há uma. */
		logo?: string;
		/** Vai no alto da folha, como a resposta que o cliente deu. */
		banner?: Snippet;
	} = $props();

	const company = $derived(sheet.company);
	const contact = $derived(
		[company.legal_name, company.document, ...company.address, company.email, company.phone].filter(
			(line) => line !== null
		)
	);
	const items = $derived(
		sheet.items.map((item) => ({
			name: item.name,
			description: item.description,
			quantity: `${formatQuantity(item.quantity)} ${item.unit}`,
			price: formatCurrency(item.unit_price),
			discount: formatDiscount(item.discount),
			total: formatCurrency(item.total)
		}))
	);
	const discounted = $derived(items.some((item) => item.discount));

	const head = 'pb-2 pe-4 font-medium last:pe-0';
	const cell = 'sm:py-3 sm:pe-4 sm:last:pe-0';
</script>

<!-- O Tailwind muda o `display` da tabela no celular, e isso apagaria o papel dela para o leitor de
     tela. Por isso os papéis vão escritos. -->
<article
	data-theme="light"
	aria-label="Proposta {sheet.number}"
	class="flex flex-col gap-8 rounded-lg border border-line bg-surface p-5 text-sm text-fg sm:p-10"
>
	{@render banner?.()}
	<header class="flex flex-wrap items-start justify-between gap-x-8 gap-y-4">
		<div class="flex min-w-0 flex-col gap-0.5">
			{#if logo}
				<img
					src={logo}
					alt={company.name}
					class="mb-2 max-h-16 max-w-48 self-start object-contain object-left"
				/>
			{/if}
			<p class="text-base font-semibold wrap-anywhere">{company.name}</p>
			{#each contact as line, position (position)}
				<p class="wrap-anywhere text-fg-muted">{line}</p>
			{/each}
		</div>
		<div class="flex flex-col gap-0.5 sm:text-right">
			<p class="font-medium tabular-nums">Proposta {sheet.number}</p>
			{#if sheet.version > 1}<p class="tabular-nums">Versão {sheet.version}</p>{/if}
			{#if sheet.sent_on}
				<p class="text-fg-muted tabular-nums">Enviada em {formatDay(sheet.sent_on)}</p>
			{/if}
			{#if sheet.valid_until}
				<p class="text-fg-muted tabular-nums">Válida até {formatDay(sheet.valid_until)}</p>
			{/if}
		</div>
	</header>

	<div class="flex flex-col gap-3">
		<svelte:element this={`h${level}`} class="text-xl font-semibold wrap-anywhere">
			{sheet.title}
		</svelte:element>
		<div class="flex flex-col gap-0.5">
			<p class="text-fg-muted">Para</p>
			<p class="font-medium wrap-anywhere">{sheet.customer.name}</p>
			{#if sheet.customer.document}<p class="text-fg-muted">{sheet.customer.document}</p>{/if}
		</div>
	</div>

	{#if sheet.intro}<p class="wrap-anywhere whitespace-pre-line">{sheet.intro}</p>{/if}

	{#if items.length}
		<!-- svelte-ignore a11y_no_redundant_roles -->
		<table role="table" class="w-full max-sm:block">
			<caption class="sr-only">Itens</caption>
			<thead role="rowgroup" class="max-sm:sr-only">
				<tr role="row" class="border-b border-line text-left text-fg-muted">
					<th role="columnheader" class={[head, 'w-2/5']}>Item</th>
					<th role="columnheader" class={head}>Quantidade</th>
					<th role="columnheader" class={[head, 'text-right']}>Preço</th>
					{#if discounted}<th role="columnheader" class={[head, 'text-right']}>Desconto</th>{/if}
					<th role="columnheader" class={[head, 'text-right']}>Total</th>
				</tr>
			</thead>
			<tbody role="rowgroup" class="max-sm:block">
				<!-- Pela posição: a API não dá identificador aos itens. -->
				{#each items as item, position (position)}
					<tr
						role="row"
						class="border-b border-line align-top max-sm:flex max-sm:flex-wrap max-sm:items-baseline max-sm:gap-x-2 max-sm:gap-y-0.5 max-sm:py-3"
					>
						<td role="cell" class={[cell, 'min-w-0 max-sm:basis-full']}>
							<p class="font-medium wrap-anywhere">{item.name}</p>
							{#if item.description}
								<p class="wrap-anywhere whitespace-pre-line text-fg-muted">{item.description}</p>
							{/if}
						</td>
						<td role="cell" class={[cell, 'wrap-anywhere tabular-nums max-sm:text-fg-muted']}>
							{item.quantity}
						</td>
						<td
							role="cell"
							class={[
								cell,
								'wrap-anywhere tabular-nums max-sm:text-fg-muted max-sm:before:content-["×_"] sm:text-right'
							]}
						>
							{item.price}
						</td>
						{#if discounted}
							<td
								role="cell"
								class={[
									cell,
									'wrap-anywhere tabular-nums sm:text-right',
									item.discount
										? 'max-sm:text-fg-muted max-sm:before:content-["−_"]'
										: 'max-sm:hidden'
								]}
							>
								{item.discount}
							</td>
						{/if}
						<td
							role="cell"
							class={[
								cell,
								'wrap-anywhere tabular-nums max-sm:ms-auto max-sm:font-medium sm:text-right'
							]}
						>
							{item.total}
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	{/if}

	<dl data-totals class="flex w-full flex-col gap-1.5 sm:max-w-72 sm:self-end">
		{#if sheet.discount}
			<div class="flex justify-between gap-4">
				<dt>Subtotal</dt>
				<dd class="text-right wrap-anywhere tabular-nums">{formatCurrency(sheet.subtotal)}</dd>
			</div>
			<div class="flex justify-between gap-4">
				<dt>Desconto</dt>
				<dd class="text-right wrap-anywhere tabular-nums">
					{formatCurrency(sheet.discount_total)}
				</dd>
			</div>
		{/if}
		<div class="flex items-baseline justify-between gap-4 text-lg font-semibold">
			<dt>Total</dt>
			<dd class="text-right wrap-anywhere tabular-nums">{formatCurrency(sheet.total)}</dd>
		</div>
	</dl>

	{#if sheet.terms}
		<section class="flex flex-col gap-2">
			<svelte:element this={`h${level + 1}`} class="font-semibold">Condições</svelte:element>
			<p class="wrap-anywhere whitespace-pre-line">{sheet.terms}</p>
		</section>
	{/if}
</article>
