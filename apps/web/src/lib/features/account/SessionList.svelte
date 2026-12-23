<!--
  Dispositivos conectados. O atual não tem botão de encerrar: para isso existe Sair.
  Encerrar os outros pede confirmação; sem JavaScript, o botão envia direto.
-->
<script lang="ts">
	import { fromAction } from 'svelte/attachments';
	import { enhance, type SubmitFunction } from '$app/forms';
	import type { components } from '#lib/api/schema.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { toastSuccess } from '#lib/utils/toast.js';
	import { describeDevice, describeLastSeen } from './device.js';

	let { sessions, now }: { sessions: components['schemas']['SessionInfo'][]; now: number } =
		$props();

	let confirming = $state(false);
	/** `id` da sessão sendo encerrada, ou `outros`. */
	let pending = $state<string>();

	const rows = $derived(
		sessions.map((session) => ({ ...session, device: describeDevice(session.user_agent) }))
	);
	const others = $derived(sessions.filter((session) => !session.current).length);

	const submit = (target: string) => {
		const onsubmit: SubmitFunction = () => {
			pending = target;
			return async ({ result, update }) => {
				await update();
				pending = undefined;
				confirming = false;
				if (result.type === 'success') void toastSuccess(String(result.data?.sessionsMessage));
			};
		};
		return fromAction<HTMLFormElement, SubmitFunction>(enhance, () => onsubmit);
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
				<form method="POST" action="?/encerrar" {@attach submit(session.id)}>
					<input type="hidden" name="id" value={session.id} />
					<Button
						type="submit"
						size="sm"
						loading={pending === session.id}
						aria-label="Desconectar {device}"
					>
						Desconectar
					</Button>
				</form>
			{/if}
		</li>
	{/each}
</ul>

{#if others > 0}
	<form
		method="POST"
		action="?/encerrar-outros"
		onsubmit={(event) => {
			event.preventDefault();
			confirming = true;
		}}
	>
		<Button type="submit">Desconectar os outros</Button>
	</form>
{/if}

<Dialog.Root bind:open={confirming}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Desconectar os outros dispositivos?</Dialog.Title>
			<Dialog.Description>
				Quem estiver usando sua conta em outro lugar vai precisar entrar de novo. Este dispositivo
				continua conectado.
			</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button onclick={() => (confirming = false)}>Cancelar</Button>
			<form method="POST" action="?/encerrar-outros" {@attach submit('outros')}>
				<Button type="submit" variant="danger" loading={pending === 'outros'}>Desconectar</Button>
			</form>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
