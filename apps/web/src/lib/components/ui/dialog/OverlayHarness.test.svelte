<!-- Só para testes: Dialog, Sheet, DropdownMenu, Tooltip e Popover lado a lado. -->
<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import * as Sheet from '#lib/components/ui/sheet/index.js';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
</script>

<Tooltip.Provider delayDuration={0}>
	<Dialog.Root>
		<Dialog.Trigger>Abrir diálogo</Dialog.Trigger>
		<Dialog.Content>
			<Dialog.Header>
				<Dialog.Title>Excluir cliente</Dialog.Title>
				<Dialog.Description>Esta ação não pode ser desfeita.</Dialog.Description>
			</Dialog.Header>
			<Dialog.Footer>
				<Button>Cancelar</Button>
				<Button variant="danger">Excluir</Button>
			</Dialog.Footer>
		</Dialog.Content>
	</Dialog.Root>

	<Sheet.Root>
		<Sheet.Trigger>Abrir menu</Sheet.Trigger>
		<Sheet.Content side="left">
			<Sheet.Title>Navegação</Sheet.Title>
			<button type="button">Início</button>
			<button type="button">Clientes</button>
		</Sheet.Content>
	</Sheet.Root>

	<DropdownMenu.Root>
		<DropdownMenu.Trigger>Ações</DropdownMenu.Trigger>
		<DropdownMenu.Content>
			<DropdownMenu.Label>Proposta</DropdownMenu.Label>
			<DropdownMenu.Item>Editar</DropdownMenu.Item>
			<DropdownMenu.Item>Duplicar</DropdownMenu.Item>
			<DropdownMenu.Separator />
			<DropdownMenu.Item>Arquivar</DropdownMenu.Item>
		</DropdownMenu.Content>
	</DropdownMenu.Root>

	<Tooltip.Root>
		<Tooltip.Trigger>Ajuda</Tooltip.Trigger>
		<Tooltip.Content>Valores sem impostos</Tooltip.Content>
	</Tooltip.Root>

	<Popover.Root>
		<Popover.Trigger>Filtros</Popover.Trigger>
		<Popover.Content>Período</Popover.Content>
	</Popover.Root>
</Tooltip.Provider>
