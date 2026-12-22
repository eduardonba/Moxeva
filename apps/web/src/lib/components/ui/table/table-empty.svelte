<!-- Estado vazio dentro da tabela: uma célula com a largura de todas as colunas. -->
<script lang="ts">
	import type { ComponentProps } from 'svelte';
	import { EmptyState } from '#lib/components/ui/empty-state/index.js';

	let { columns, ...rest }: Omit<ComponentProps<typeof EmptyState>, 'class'> & { columns: number } =
		$props();
</script>

<tr>
	<td colspan={columns}><EmptyState {...rest} class="rounded-none border-0" /></td>
</tr>
