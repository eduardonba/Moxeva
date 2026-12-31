<!-- Os planos lado a lado. No celular, o preço, os limites e o botão vão embaixo do nome. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { ConfirmForm } from '#lib/components/ui/confirm-form/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import { formatCurrency, formatDay, formatWhole } from '#lib/utils/format.js';
	import DemoNotice from './DemoNotice.svelte';
	import { lowerQuestion, planLimits, type Plan, type Subscription } from './plan.js';

	let {
		plans,
		subscription,
		canChange,
		onresult
	}: {
		/** Do menor para o maior. */
		plans: Plan[];
		subscription: Subscription;
		canChange: boolean;
		onresult?: (result: ActionResult) => void;
	} = $props();

	const rows = $derived.by(() => {
		const current = plans.findIndex(({ key }) => key === subscription.plan.key);
		return plans.map((plan, index) => {
			const starts = subscription.next?.plan === plan.key ? subscription.next.on : undefined;
			return {
				plan,
				price: formatCurrency(plan.price_monthly),
				limits: Object.values(planLimits(plan)).join(' · '),
				isCurrent: index === current,
				starts: starts && formatDay(starts),
				label: `Mudar para o ${plan.name}`,
				/** Para onde a troca vai. Vazio quando não há o que trocar. */
				change: index === current || starts ? undefined : index > current ? 'up' : 'down'
			};
		});
	});
</script>

{#snippet button({ plan, change, label }: (typeof rows)[number])}
	{#if canChange && change}
		<div class="flex flex-col items-start gap-1.5">
			{#if change === 'up'}
				<ActionForm action="?/subir" fields={{ plan: plan.key }} {onresult}>
					{#snippet children(pending)}
						<Button type="submit" loading={pending}>{label}</Button>
					{/snippet}
				</ActionForm>
			{:else}
				<ConfirmForm
					action="?/descer"
					fields={{ plan: plan.key }}
					{label}
					{...lowerQuestion(subscription, plan)}
					{onresult}
				/>
			{/if}
			<DemoNotice small />
		</div>
	{/if}
{/snippet}

<Table.Root>
	<Table.Caption class="sr-only">Planos</Table.Caption>
	<Table.Header>
		<Table.Row>
			<Table.Head>Plano</Table.Head>
			<Table.Head numeric class="max-md:hidden">Preço por mês</Table.Head>
			<Table.Head numeric class="max-md:hidden">Pessoas</Table.Head>
			<Table.Head numeric class="max-md:hidden">Clientes ativos</Table.Head>
			<Table.Head numeric class="max-md:hidden">Propostas por mês</Table.Head>
			{#if canChange}
				<Table.Head class="max-md:hidden"><span class="sr-only">Trocar</span></Table.Head>
			{/if}
		</Table.Row>
	</Table.Header>
	<Table.Body>
		{#each rows as row (row.plan.key)}
			<Table.Row>
				<Table.Cell>
					<div class="flex flex-wrap items-center gap-2">
						<span class="font-medium">{row.plan.name}</span>
						{#if row.isCurrent}<Badge variant="info">Plano atual</Badge>{/if}
						{#if row.starts}<Badge>A partir de {row.starts}</Badge>{/if}
					</div>
					<div class="mt-1 flex flex-col gap-1 md:hidden">
						<p class="tabular-nums">{row.price} por mês</p>
						<p class="text-fg-muted">{row.limits}</p>
						{@render button(row)}
					</div>
				</Table.Cell>
				<Table.Cell numeric class="max-md:hidden">{row.price}</Table.Cell>
				<Table.Cell numeric class="max-md:hidden">{formatWhole(row.plan.max_members)}</Table.Cell>
				<Table.Cell numeric class="max-md:hidden">{formatWhole(row.plan.max_customers)}</Table.Cell>
				<Table.Cell numeric class="max-md:hidden">
					{row.plan.max_proposals_month === null
						? 'Sem limite'
						: formatWhole(row.plan.max_proposals_month)}
				</Table.Cell>
				{#if canChange}
					<Table.Cell class="max-md:hidden">{@render button(row)}</Table.Cell>
				{/if}
			</Table.Row>
		{/each}
	</Table.Body>
</Table.Root>
