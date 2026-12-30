<!-- Uma linha acima do formulário, para quem está perto de um limite do plano. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import * as Alert from '#lib/components/ui/alert/index.js';

	let {
		text,
		slug
	}: {
		/** O que `planNotice` respondeu. Vazio quando o limite está longe. */
		text: string | undefined;
		slug: string;
	} = $props();
</script>

{#if text}
	<Alert.Root variant="warning" role="note">
		<Alert.Description>
			{text}
			<a
				href={resolve('/(app)/t/[slug=slug]/configuracoes/plano', { slug })}
				class="font-medium underline underline-offset-2"
			>
				Ver plano e uso
			</a>
		</Alert.Description>
	</Alert.Root>
{/if}
