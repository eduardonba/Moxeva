<!--
  Pessoas da empresa. Quem pode ser gerenciado tem "Gerenciar", um <details>, que abre também sem
  JavaScript. A API diz em `manageable` quem são, e confere de novo a cada mudança.
-->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import type { components } from '#lib/api/schema.js';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { ConfirmForm } from '#lib/components/ui/confirm-form/index.js';
	import { ROLE_LABEL, type Role } from '#lib/features/tenants/roles.js';
	import RoleField from './RoleField.svelte';

	let {
		members,
		roles,
		onresult
	}: {
		members: components['schemas']['Member'][];
		/** Funções que a pessoa conectada pode dar. */
		roles: readonly Role[];
		onresult?: (result: ActionResult) => void;
	} = $props();
</script>

<ul class="divide-y divide-line rounded-lg border border-line bg-surface">
	{#each members as member (member.id)}
		<li class="flex flex-col gap-2 px-4 py-3 text-sm">
			<div class="flex items-center gap-3">
				<div class="flex min-w-0 flex-1 flex-col gap-0.5">
					<p class="flex items-center gap-2">
						<span class="truncate font-medium" title={member.name}>{member.name}</span>
						{#if member.is_self}<Badge variant="info" class="shrink-0">Você</Badge>{/if}
					</p>
					<p class="truncate text-fg-muted" title={member.email}>{member.email}</p>
				</div>
				<span class="shrink-0 text-fg-muted">{ROLE_LABEL[member.role]}</span>
			</div>
			{#if member.manageable}
				<details>
					<summary
						class="max-w-full cursor-pointer truncate rounded-sm font-medium text-link hover:underline"
					>
						Gerenciar <span class="sr-only">{member.name}</span>
					</summary>
					<div class="flex max-w-sm flex-col items-start gap-4 pt-3 pb-1">
						<ActionForm
							action="?/funcao"
							fields={{ id: member.id }}
							class="flex w-full flex-col items-start gap-4"
							{onresult}
						>
							{#snippet children(pending)}
								<RoleField value={member.role} {roles} />
								<Button type="submit" size="sm" loading={pending}>Mudar função</Button>
							{/snippet}
						</ActionForm>
						<ConfirmForm
							action="?/remover"
							fields={{ id: member.id }}
							label="Remover"
							accessibleLabel="Remover {member.name}"
							title="Remover {member.name}?"
							description="{member.name} perde o acesso agora, e os convites que enviou são cancelados."
							confirmLabel="Remover da empresa"
							size="sm"
							{onresult}
						/>
					</div>
				</details>
			{/if}
		</li>
	{/each}
</ul>
