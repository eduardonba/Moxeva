<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { cn } from '#lib/utils/cn.js';
	import { ALERT_VARIANTS, type AlertVariant } from './variants.js';

	let {
		variant = 'info',
		class: className,
		children,
		...rest
	}: HTMLAttributes<HTMLDivElement> & { variant?: AlertVariant } = $props();

	const config = $derived(ALERT_VARIANTS[variant]);
</script>

<div
	role={config.role}
	class={cn('flex gap-3 rounded-lg px-4 py-3 text-sm', config.class, className)}
	{...rest}
>
	<Icon icon={config.icon} size="md" class="mt-px" />
	<div class="flex min-w-0 flex-col gap-0.5 break-words">{@render children?.()}</div>
</div>
