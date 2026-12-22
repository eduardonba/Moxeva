<!--
  Linhas de carregamento, com a altura de uma linha real para a tabela não pular.
  Escondidas do leitor de tela: marque a tabela com aria-busy enquanto carrega.
-->
<script lang="ts">
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';

	let { columns, rows = 5 }: { columns: number; rows?: number } = $props();
</script>

{#each { length: rows }, row (row)}
	<tr aria-hidden="true" class="border-b border-line">
		{#each { length: columns }, column (column)}
			<td class="px-3 py-2.5"><Skeleton class="my-0.5 h-4 w-full" /></td>
		{/each}
	</tr>
{/each}
