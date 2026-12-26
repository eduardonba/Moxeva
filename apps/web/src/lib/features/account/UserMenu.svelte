<!-- Menu da pessoa conectada. Sair é um formulário POST: um link poderia ser aberto sem querer. -->
<script lang="ts">
	import CaretDown from 'phosphor-svelte/lib/CaretDown';
	import UserCircle from 'phosphor-svelte/lib/UserCircle';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { clearTabDrafts } from '#lib/utils/tab-draft.js';

	let { name, email }: { name: string; email: string } = $props();

	let signOutForm: HTMLFormElement;
</script>

<!-- O que ficou por salvar nesta aba não pode ficar para quem entrar depois. -->
<form
	method="POST"
	action={resolve('/sair')}
	bind:this={signOutForm}
	onsubmit={clearTabDrafts}
	class="contents"
>
	<!-- Sem JavaScript o menu não abre; sair precisa funcionar mesmo assim. -->
	<noscript><Button type="submit" variant="ghost">Sair</Button></noscript>
</form>
<DropdownMenu.Root>
	<DropdownMenu.Trigger>
		{#snippet child({ props })}
			<Button
				{...props}
				variant="ghost"
				class="max-w-48 max-sm:px-2"
				aria-label="Menu da conta de {name}"
			>
				<!-- No celular o espaço do cabeçalho fica para o nome da empresa. -->
				<Icon icon={UserCircle} size="md" class="sm:hidden" />
				<span class="truncate max-sm:hidden">{name}</span>
				<Icon icon={CaretDown} size="sm" />
			</Button>
		{/snippet}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-60">
		<DropdownMenu.Group>
			<DropdownMenu.Label class="truncate">{email}</DropdownMenu.Label>
			<DropdownMenu.Item>
				{#snippet child({ props })}
					<a {...props} href={resolve('/(app)/empresas')}>Suas empresas</a>
				{/snippet}
			</DropdownMenu.Item>
			<DropdownMenu.Item>
				{#snippet child({ props })}
					<a {...props} href={resolve('/(app)/conta')}>Minha conta</a>
				{/snippet}
			</DropdownMenu.Item>
			<DropdownMenu.Item>
				{#snippet child({ props })}
					<a {...props} href={resolve('/(app)/conta/seguranca')}>Segurança</a>
				{/snippet}
			</DropdownMenu.Item>
		</DropdownMenu.Group>
		<DropdownMenu.Separator />
		<DropdownMenu.Item onSelect={() => signOutForm.requestSubmit()}>Sair</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>
