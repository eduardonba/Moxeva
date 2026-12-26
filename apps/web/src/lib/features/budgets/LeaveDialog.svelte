<!-- A pergunta antes de sair do orçamento com mudanças por salvar. -->
<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';

	let { open = $bindable(), onleave }: { open: boolean; onleave: () => void } = $props();
</script>

<Dialog.Root bind:open>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Sair sem salvar?</Dialog.Title>
			<Dialog.Description>
				O que você digitou fica guardado só nesta aba e volta quando você abrir este orçamento de
				novo por ela.
			</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button onclick={() => (open = false)}>Continuar editando</Button>
			<Button variant="primary" onclick={onleave}>Sair sem salvar</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
