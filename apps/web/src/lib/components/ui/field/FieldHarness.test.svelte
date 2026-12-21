<!-- Só para testes: Field envolvendo um Input. -->
<script lang="ts">
	import { Input } from '#lib/components/ui/input/index.js';
	import { Field } from './index.js';

	let props: { label: string; description?: string; error?: string; required?: boolean } = $props();
</script>

<Field {...props}>
	{#snippet children(control)}
		<Input {...control} />
	{/snippet}
</Field>
