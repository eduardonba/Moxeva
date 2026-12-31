<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { resolve } from '$app/paths';
	import { PageHeader } from '#lib/components/layout/index.js';
	import { Pagination } from '#lib/components/ui/pagination/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import PlanNotice from '#lib/features/billing/PlanNotice.svelte';
	import InvitationList from '#lib/features/members/InvitationList.svelte';
	import InviteForm from '#lib/features/members/InviteForm.svelte';
	import MemberList from '#lib/features/members/MemberList.svelte';
	import { announce } from '#lib/utils/announce.js';
	import type { PageProps } from './$types';

	let { data, form: result }: PageProps = $props();

	const canManage = $derived(data.tenant.permissions.includes('members.manage'));
	const pages = $derived(Math.ceil(data.members.total / data.members.page_size));
	const address = $derived(resolve('/(app)/t/[slug=slug]/membros', { slug: data.tenant.slug }));

	const answer = $derived(result && 'notice' in result ? result : undefined);
	// Sem nenhum convite, a parte deles some, e o aviso sobre o último vai para a outra.
	const place = $derived(data.invitations.length ? answer?.place : answer && 'pessoas');

	let people = $state<HTMLElement>();
	let invitations = $state<HTMLElement | null>();

	/** Quem foi removido leva o botão junto, e o foco precisa ir para um lugar que existe. */
	const onresult = (outcome: ActionResult) => announce(outcome, people);
	const onInvitationResult = (outcome: ActionResult) => announce(outcome, invitations ?? people);
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: membros`)}</title>
</svelte:head>

<PageHeader title="Membros" />

{#if canManage}
	<section aria-labelledby="convidar" class="flex flex-col gap-4">
		<h2 id="convidar" class="font-semibold">Convidar</h2>
		<PlanNotice text={data.planNotice} slug={data.tenant.slug} />
		<!-- O que foi digitado para uma empresa não passa para a outra, ao trocar no seletor. -->
		{#key data.tenant.slug}
			<InviteForm data={data.form} roles={data.members.assignable_roles} />
		{/key}
	</section>
{/if}

{#if data.invitations.length}
	<section aria-labelledby="convites" class="flex flex-col gap-4">
		<h2 id="convites" tabindex="-1" bind:this={invitations} class="font-semibold">
			Convites em aberto
		</h2>
		<FormAlert message={place === 'convites' ? answer?.notice : undefined} />
		<InvitationList invitations={data.invitations} now={data.now} onresult={onInvitationResult} />
	</section>
{/if}

<section aria-labelledby="pessoas" class="flex flex-col gap-4">
	<h2 id="pessoas" tabindex="-1" bind:this={people} class="font-semibold">Pessoas</h2>
	<FormAlert message={place === 'pessoas' ? answer?.notice : undefined} />
	<MemberList members={data.members.items} roles={data.members.assignable_roles} {onresult} />
	{#if pages > 1}
		<Pagination
			page={data.members.page}
			total={pages}
			label="Páginas de pessoas"
			href={(page) => `${address}?pagina=${page}`}
		/>
	{/if}
</section>
