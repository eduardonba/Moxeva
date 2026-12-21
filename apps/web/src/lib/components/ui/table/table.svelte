<script lang="ts">
	import type { HTMLTableAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let { class: className, children, ...rest }: HTMLTableAttributes = $props();
</script>

<div class="relative w-full overflow-x-auto rounded-lg border border-line">
	<table class={cn('w-full caption-bottom border-collapse text-sm', className)} {...rest}>
		{@render children?.()}
	</table>
</div>
