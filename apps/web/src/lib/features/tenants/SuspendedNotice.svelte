<!-- Faixa de uma empresa suspensa, no topo de todas as páginas dela. -->
<script lang="ts">
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { describeSuspension, type Suspension } from './suspension.js';

	let { suspension }: { suspension: Suspension } = $props();

	const { title, detail } = $derived(describeSuspension(suspension));
</script>

<!-- Está sempre lá: anunciar a cada página cansaria quem usa leitor de tela. -->
<Alert.Root variant="warning" role="note" aria-label="Empresa suspensa">
	<Alert.Title>{title}</Alert.Title>
	<Alert.Description>{detail}</Alert.Description>
</Alert.Root>
