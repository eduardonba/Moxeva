<!-- Problema que vale para o formulário inteiro. Problema de um campo aparece no campo. -->
<script lang="ts">
	import * as Alert from '#lib/components/ui/alert/index.js';
	import type { FormMessage } from '#lib/utils/api-form.js';

	let { message }: { message: FormMessage | undefined } = $props();
</script>

{#if message?.kind === 'error'}
	<Alert.Root variant="danger">
		<Alert.Description>{message.text}</Alert.Description>
	</Alert.Root>
{:else if message?.kind === 'success'}
	<!-- Com JavaScript a confirmação aparece como toast (apiForm). -->
	<noscript>
		<Alert.Root variant="success">
			<Alert.Description>{message.text}</Alert.Description>
		</Alert.Root>
	</noscript>
{/if}
