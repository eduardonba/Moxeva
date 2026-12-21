<!-- Marca só com o nome, até existir um logotipo (design, seção 4.6). -->
<script lang="ts">
	import { BRAND } from '#lib/config/brand.js';

	let { size = 'md' }: { size?: 'sm' | 'md' } = $props();
</script>

<span
	aria-label={BRAND.name}
	class={['font-semibold tracking-tight text-fg', size === 'sm' ? 'text-sm' : 'text-base']}
>
	{BRAND.name}
</span>
