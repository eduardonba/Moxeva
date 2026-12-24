<!-- Empresa aberta, com um menu para ir para outra ou criar mais uma. -->
<script lang="ts">
	import CaretUpDown from 'phosphor-svelte/lib/CaretUpDown';
	import Check from 'phosphor-svelte/lib/Check';
	import Plus from 'phosphor-svelte/lib/Plus';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Icon } from '#lib/components/ui/icon/index.js';

	type Tenant = { slug: string; name: string };

	let { current, tenants }: { current: Tenant; tenants: Tenant[] } = $props();
</script>

<!-- Sem JavaScript o menu não abre; a lista de empresas faz o mesmo papel. -->
<noscript><a href={resolve('/(app)/empresas')} class="text-sm">Trocar de empresa</a></noscript>
<DropdownMenu.Root>
	<DropdownMenu.Trigger>
		{#snippet child({ props })}
			<Button
				{...props}
				variant="ghost"
				class="max-w-64 shrink px-2"
				aria-label="Trocar de empresa, atual: {current.name}"
			>
				<span class="truncate">{current.name}</span>
				<Icon icon={CaretUpDown} size="sm" />
			</Button>
		{/snippet}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content
		align="start"
		class="flex max-h-(--bits-dropdown-menu-content-available-height) w-64 flex-col"
	>
		<!-- Só a lista rola: criar empresa fica sempre à vista. E os links não carregam ao passar o
		mouse, porque a API guardaria a empresa como a última aberta. -->
		<DropdownMenu.Group
			data-sveltekit-preload-data="false"
			class="max-h-72 min-h-0 overflow-y-auto"
		>
			<DropdownMenu.Label>Suas empresas</DropdownMenu.Label>
			{#each tenants as tenant (tenant.slug)}
				<DropdownMenu.Item>
					{#snippet child({ props })}
						<a
							{...props}
							href={resolve('/(app)/t/[slug=slug]', { slug: tenant.slug })}
							aria-current={tenant.slug === current.slug ? 'true' : undefined}
						>
							<span class="min-w-0 flex-1 truncate">{tenant.name}</span>
							{#if tenant.slug === current.slug}<Icon icon={Check} size="sm" />{/if}
						</a>
					{/snippet}
				</DropdownMenu.Item>
			{/each}
		</DropdownMenu.Group>
		<DropdownMenu.Separator />
		<DropdownMenu.Item>
			{#snippet child({ props })}
				<a {...props} href={resolve('/(app)/empresas/nova')}>
					<Icon icon={Plus} size="sm" />
					Criar empresa
				</a>
			{/snippet}
		</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>
