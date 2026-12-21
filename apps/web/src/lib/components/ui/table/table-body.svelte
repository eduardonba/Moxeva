<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import TableSection from './table-section.svelte';

	let props: HTMLAttributes<HTMLTableSectionElement> = $props();
</script>

<TableSection as="tbody" {...props} />
