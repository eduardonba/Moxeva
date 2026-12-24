<!-- Link de e-mail vencido, já usado ou digitado errado. A API não diz qual dos três. -->
<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import AuthCard from './AuthCard.svelte';

	let {
		href,
		action,
		description = 'Ele pode ter vencido ou já ter sido usado.'
	}: { href: string; action: string; description?: string } = $props();
</script>

<AuthCard title="Este link não funciona mais" {description}>
	<Button {href} variant="primary">{action}</Button>
</AuthCard>
