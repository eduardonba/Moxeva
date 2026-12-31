<!-- Uma empresa: os Donos, o uso, o plano e a suspensão. Nada do que ela guarda aparece aqui. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { resolve } from '$app/paths';
	import { Breadcrumbs, PageHeader } from '#lib/components/layout/index.js';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { NativeSelect } from '#lib/components/ui/native-select/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import PlanUsage from '#lib/features/billing/PlanUsage.svelte';
	import { REASON_LABEL } from '#lib/features/tenants/suspension.js';
	import SuspensionForm from '#lib/features/platform/SuspensionForm.svelte';
	import { announce } from '#lib/utils/announce.js';
	import { formatDate, formatDay } from '#lib/utils/format.js';
	import type { PageProps } from './$types';

	let { data, form: result }: PageProps = $props();

	const tenant = $derived(data.tenant);
	const suspension = $derived(tenant.suspension);

	let heading = $state<HTMLElement>();
	/** O botão de reativar some, e o foco precisa ir para um lugar que existe. */
	const onresult = (outcome: ActionResult) => announce(outcome, heading);
</script>

<svelte:head>
	<title>{pageTitle(`Administração: ${tenant.name}`)}</title>
</svelte:head>

<Breadcrumbs items={[{ label: 'Empresas', href: resolve('/admin') }, { label: tenant.name }]} />

<PageHeader
	bind:heading
	title={tenant.name}
	description="Endereço {tenant.slug}. Criada em {formatDate(tenant.created_at)}."
/>

<FormAlert message={result && 'notice' in result ? result.notice : undefined} />

{#if suspension}
	<Alert.Root variant="danger" role="note">
		<Alert.Title>Suspensa desde {formatDate(suspension.since)}</Alert.Title>
		<Alert.Description>Motivo: {REASON_LABEL[suspension.reason]}.</Alert.Description>
		<ActionForm action="?/reativar" class="mt-2" {onresult}>
			{#snippet children(pending)}
				<Button type="submit" loading={pending}>Reativar empresa</Button>
			{/snippet}
		</ActionForm>
	</Alert.Root>
{/if}

<section aria-labelledby="donos" class="flex flex-col gap-4">
	<h2 id="donos" class="font-semibold">Donos</h2>
	<ul class="flex flex-col gap-1 text-sm">
		{#each tenant.owners as { name, email } (email)}
			<li class="wrap-anywhere">{name} <span class="text-fg-muted">{email}</span></li>
		{:else}
			<li class="text-fg-muted">Nenhum</li>
		{/each}
	</ul>
</section>

<section aria-labelledby="uso" class="flex flex-col gap-4">
	<h2 id="uso" class="font-semibold">Uso</h2>
	<PlanUsage subscription={tenant} />
</section>

<section aria-labelledby="plano" class="flex flex-col gap-4">
	<div class="flex flex-col gap-1">
		<h2 id="plano" class="font-semibold">Plano</h2>
		<p class="text-sm">
			A empresa está no plano {tenant.plan.name}.
			{#if tenant.next_plan}
				Um Dono marcou a troca para o {tenant.next_plan.name} em {formatDay(tenant.next_plan.on)}.
			{/if}
		</p>
		<p class="text-sm text-fg-muted">
			Trocar aqui vale na hora, desfaz a troca marcada e aparece na auditoria da empresa. Um Dono
			pode trocar de novo depois. Nada é apagado se o plano for menor que o uso.
		</p>
	</div>
	<ActionForm action="?/plano" class="flex max-w-xl flex-wrap items-end gap-3" {onresult}>
		{#snippet children(pending)}
			<div class="grow">
				<Field label="Plano novo">
					{#snippet children(control)}
						<NativeSelect
							{...control}
							name="plan"
							options={data.plans.map(({ key, name }) => ({ value: key, label: name }))}
							value={tenant.plan.key}
						/>
					{/snippet}
				</Field>
			</div>
			<Button type="submit" loading={pending}>Trocar plano</Button>
		{/snippet}
	</ActionForm>
</section>

<section aria-labelledby="suspensao" class="flex flex-col gap-4">
	<h2 id="suspensao" class="font-semibold">
		{suspension ? 'Motivo da suspensão' : 'Suspender'}
	</h2>
	<!-- Refeito quando a situação muda: o motivo e o endereço digitados eram da anterior. -->
	{#key suspension?.since}
		<SuspensionForm data={data.suspensionForm} slug={tenant.slug} suspended={Boolean(suspension)} />
	{/key}
</section>
