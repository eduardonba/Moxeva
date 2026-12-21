<!-- Só para testes. -->
<script lang="ts">
	import * as Alert from './index.js';

	let { variant }: { variant: 'info' | 'success' | 'warning' | 'danger' } = $props();
</script>

<Alert.Root {variant}>
	<Alert.Title>Título do alerta</Alert.Title>
	<Alert.Description>Detalhe do alerta</Alert.Description>
</Alert.Root>
