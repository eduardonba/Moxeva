<!--
  Dispositivos conectados. O atual não tem botão de encerrar: para isso existe Sair.
  Encerrar os outros pede confirmação; sem JavaScript, o botão envia direto.
-->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import type { components } from '#lib/api/schema.js';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { ConfirmForm } from '#lib/components/ui/confirm-form/index.js';
	import { toastSuccess } from '#lib/utils/toast.js';
	import { describeDevice, describeLastSeen } from './device.js';

	let { sessions, now }: { sessions: components['schemas']['SessionInfo'][]; now: number } =
		$props();

	const rows = $derived(
		sessions.map((session) => ({ ...session, device: describeDevice(session.user_agent) }))
	);
	const others = $derived(sessions.filter((session) => !session.current).length);

	const announce = (result: ActionResult) => {
		if (result.type === 'success') void toastSuccess(String(result.data?.sessionsMessage));
	};
</script>

<ul class="flex flex-col divide-y divide-line rounded-lg border border-line bg-surface">
	{#each rows as { device, ...session } (session.id)}
		<li class="flex items-center justify-between gap-4 px-4 py-3">
			<div class="flex min-w-0 flex-col gap-0.5">
				<div class="flex flex-wrap items-center gap-2">
					<span class="text-sm font-medium">{device}</span>
					{#if session.current}<Badge variant="info">Este dispositivo</Badge>{/if}
				</div>
				<p class="text-xs break-words text-fg-muted">
					{describeLastSeen(session.last_seen_at, now)} · {session.ip}
				</p>
			</div>
			{#if !session.current}
				<ActionForm action="?/encerrar" fields={{ id: session.id }} onresult={announce}>
					{#snippet children(pending)}
						<Button type="submit" size="sm" loading={pending} aria-label="Desconectar {device}">
							Desconectar
						</Button>
					{/snippet}
				</ActionForm>
			{/if}
		</li>
	{/each}
</ul>

{#if others > 0}
	<ConfirmForm
		action="?/encerrar-outros"
		label="Desconectar os outros"
		title="Desconectar os outros dispositivos?"
		description="Quem estiver usando sua conta em outro lugar vai precisar entrar de novo. Este dispositivo continua conectado."
		confirmLabel="Desconectar"
		onresult={announce}
	/>
{/if}
