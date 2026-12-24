<!-- Convites que ninguém aceitou nem cancelou. Um vencido fica aqui até ser reenviado ou cancelado. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import type { components } from '#lib/api/schema.js';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { ConfirmForm } from '#lib/components/ui/confirm-form/index.js';
	import { ROLE_LABEL } from '#lib/features/tenants/roles.js';
	import { describeExpiry } from './expiry.js';

	let {
		invitations,
		now,
		onresult
	}: {
		invitations: components['schemas']['Invitation'][];
		now: number;
		onresult?: (result: ActionResult) => void;
	} = $props();
</script>

<ul class="divide-y divide-line rounded-lg border border-line bg-surface">
	{#each invitations as invitation (invitation.id)}
		<li
			class="flex flex-col gap-3 px-4 py-3 text-sm sm:flex-row sm:items-center sm:justify-between"
		>
			<div class="flex min-w-0 flex-col gap-0.5">
				<p class="truncate font-medium" title={invitation.email}>{invitation.email}</p>
				<p class="break-words text-fg-muted">
					{ROLE_LABEL[invitation.role]} · Convite de {invitation.invited_by} ·
					{#if invitation.expired}
						<Badge variant="warning">Vencido</Badge>
					{:else}
						{describeExpiry(invitation.expires_at, now)}
					{/if}
				</p>
			</div>
			{#if invitation.manageable}
				<div class="flex shrink-0 gap-2">
					<ActionForm action="?/reenviar" fields={{ id: invitation.id }} {onresult}>
						{#snippet children(pending)}
							<Button
								type="submit"
								size="sm"
								loading={pending}
								aria-label="Reenviar convite para {invitation.email}"
							>
								Reenviar
							</Button>
						{/snippet}
					</ActionForm>
					<ConfirmForm
						action="?/cancelar"
						fields={{ id: invitation.id }}
						label="Cancelar"
						accessibleLabel="Cancelar convite para {invitation.email}"
						title="Cancelar o convite para {invitation.email}?"
						description="O link que essa pessoa recebeu deixa de funcionar."
						confirmLabel="Cancelar convite"
						dismissLabel="Voltar"
						size="sm"
						variant="ghost"
						{onresult}
					/>
				</div>
			{/if}
		</li>
	{/each}
</ul>
