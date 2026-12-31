<!-- O plano da empresa: quanto já foi usado, os outros planos e a troca. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { resolve } from '$app/paths';
	import { PageHeader } from '#lib/components/layout/index.js';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { ConfirmQuestion } from '#lib/components/ui/confirm-form/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import DemoNotice from '#lib/features/billing/DemoNotice.svelte';
	import { lowerQuestion } from '#lib/features/billing/plan.js';
	import PlanTable from '#lib/features/billing/PlanTable.svelte';
	import PlanUsage from '#lib/features/billing/PlanUsage.svelte';
	import { announce } from '#lib/utils/announce.js';
	import { formatDay } from '#lib/utils/format.js';
	import type { PageProps } from './$types';

	let { data, form: result }: PageProps = $props();

	const subscription = $derived(data.subscription);
	const canChange = $derived(data.tenant.permissions.includes('billing.manage'));
	const address = $derived(
		resolve('/(app)/t/[slug=slug]/configuracoes/plano', { slug: data.tenant.slug })
	);
	/** O plano menor que a pessoa escolheu antes de o JavaScript carregar. */
	const lower = $derived(
		result && 'confirming' in result
			? data.plans.find(({ key }) => key === result.confirming)
			: undefined
	);

	let heading = $state<HTMLElement>();
	/** O botão usado some com a troca, e o foco precisa ir para um lugar que existe. */
	const onresult = (outcome: ActionResult) => announce(outcome, heading);
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: plano`)}</title>
</svelte:head>

<PageHeader
	bind:heading
	title="Plano"
	description="A empresa está no plano {subscription.plan.name}."
/>
<DemoNotice />
<FormAlert message={result && 'notice' in result ? result.notice : undefined} />
{#if lower}
	<ConfirmQuestion
		action="?/descer"
		fields={{ plan: lower.key }}
		{...lowerQuestion(subscription, lower)}
		cancelHref={address}
		{onresult}
	/>
{/if}

{#if subscription.next}
	<Alert.Root variant="warning" role="note">
		<Alert.Description>
			A empresa passa ao {subscription.next.name} em {formatDay(subscription.next.on)}.
		</Alert.Description>
		{#if canChange}
			<ActionForm action="?/desistir" class="mt-2" {onresult}>
				{#snippet children(pending)}
					<Button type="submit" loading={pending}>Continuar no {subscription.plan.name}</Button>
				{/snippet}
			</ActionForm>
		{/if}
	</Alert.Root>
{/if}

<section aria-labelledby="uso" class="flex flex-col gap-4">
	<h2 id="uso" class="font-semibold">Uso</h2>
	<PlanUsage {subscription} />
</section>

<section aria-labelledby="planos" class="flex flex-col gap-4">
	<h2 id="planos" class="font-semibold">Planos</h2>
	{#if !canChange && !data.tenant.suspension}<p class="text-sm text-fg-muted">
			Só um Dono pode mudar de plano.
		</p>{/if}
	<PlanTable plans={data.plans} {subscription} {canChange} {onresult} />
	<p class="text-sm text-fg-muted">
		Os preços são provisórios. Cada empresa guarda até 10.000 clientes, contando os arquivados.
	</p>
</section>
