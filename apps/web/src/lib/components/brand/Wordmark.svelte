<!-- Marca só com o nome, até existir um logotipo (design, seção 4.6). -->
<script lang="ts">
	import { BRAND } from '#lib/config/brand.js';

	let { size = 'md' }: { size?: 'sm' | 'md' | 'lg' } = $props();

	const SIZES = { sm: 'text-sm', md: 'text-base', lg: 'text-3xl' } as const;
</script>

<span class={['font-semibold tracking-tight text-fg', SIZES[size]]}>
	{BRAND.name}
</span>
