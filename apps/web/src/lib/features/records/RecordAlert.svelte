<!--
  Resposta que vale para o formulário inteiro de um cadastro. Além das comuns, explica as duas
  recusas que dependem de outro cadastro: alguém salvou antes, ou o valor já é de outro.
-->
<script lang="ts">
	import * as Alert from '#lib/components/ui/alert/index.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import type { FormMessage } from '#lib/utils/api-form.js';
	import { reveal } from '#lib/utils/reveal.js';

	let {
		message,
		subject = 'este cadastro',
		href
	}: {
		message: FormMessage | undefined;
		/** O que estava sendo editado. */
		subject?: string;
		/** Endereço já resolvido (resolve() de $app/paths) de um cadastro do mesmo tipo. */
		href: (id: string) => string;
	} = $props();
</script>

{#if message?.kind === 'stale'}
	{#key message}
		<Alert.Root variant="danger" class="scroll-m-4" {@attach reveal}>
			<Alert.Title>Alguém salvou {subject} enquanto você editava</Alert.Title>
			<Alert.Description class="flex flex-col gap-2">
				{#if message.changes.length}
					<p>Isto é o que está salvo agora e é diferente do que está na tela:</p>
					<dl class="flex flex-col gap-1">
						{#each message.changes as { label, value } (label)}
							<div>
								<dt class="inline font-medium">{label}</dt>
								<dd class="inline whitespace-pre-line">{value || 'vazio'}</dd>
							</div>
						{/each}
					</dl>
					<p>Se salvar de novo, o que está na tela substitui.</p>
				{:else}
					<p>O que está salvo agora é igual ao que está na tela.</p>
				{/if}
			</Alert.Description>
		</Alert.Root>
	{/key}
{:else if message?.kind === 'duplicate'}
	{#key message}
		<Alert.Root variant="danger" class="scroll-m-4" {@attach reveal}>
			<Alert.Description>
				{#if message.existing}
					{message.existing.archived
						? 'O outro cadastro está arquivado. Abra-o para desarquivar.'
						: 'Confira se não é o mesmo cadastro.'}
					<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
					<a href={href(message.existing.id)} class="font-medium underline underline-offset-2">
						Abrir o cadastro que já existe
					</a>
				{:else}
					O outro cadastro acabou de ser excluído. Tente salvar de novo.
				{/if}
			</Alert.Description>
		</Alert.Root>
	{/key}
{:else}
	<FormAlert {message} />
{/if}
