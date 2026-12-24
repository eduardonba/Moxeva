<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import { ConfirmForm } from '#lib/components/ui/confirm-form/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import * as Sheet from '#lib/components/ui/sheet/index.js';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import { buttonVariants } from '#lib/components/ui/button/index.js';
	import CatalogSection from './CatalogSection.svelte';
	import Group from './Group.svelte';

	const trigger = buttonVariants({ variant: 'secondary' });
</script>

<CatalogSection
	id="camadas"
	title="Camadas"
	description="Diálogo, painel lateral, menu, dica e balão. Fecham com Esc e devolvem o foco."
>
	<Tooltip.Provider delayDuration={200}>
		<Group title="Abrir">
			<Dialog.Root>
				<Dialog.Trigger class={trigger}>Abrir diálogo</Dialog.Trigger>
				<Dialog.Content>
					<Dialog.Header>
						<Dialog.Title>Excluir cliente</Dialog.Title>
						<Dialog.Description>
							As propostas do cliente continuam no histórico. Esta ação não pode ser desfeita.
						</Dialog.Description>
					</Dialog.Header>
					<Dialog.Footer>
						<Dialog.Close class={trigger}>Cancelar</Dialog.Close>
						<Button variant="danger">Excluir</Button>
					</Dialog.Footer>
				</Dialog.Content>
			</Dialog.Root>

			<Sheet.Root>
				<Sheet.Trigger class={trigger}>Abrir painel</Sheet.Trigger>
				<Sheet.Content side="right">
					<Sheet.Title>Filtros</Sheet.Title>
					<Sheet.Description>Refine a lista de propostas.</Sheet.Description>
				</Sheet.Content>
			</Sheet.Root>

			<DropdownMenu.Root>
				<DropdownMenu.Trigger class={trigger}>Ações</DropdownMenu.Trigger>
				<DropdownMenu.Content>
					<DropdownMenu.Label>Proposta</DropdownMenu.Label>
					<DropdownMenu.Item>Duplicar</DropdownMenu.Item>
					<DropdownMenu.Item>Copiar link</DropdownMenu.Item>
					<DropdownMenu.Separator />
					<DropdownMenu.Item>Revogar link</DropdownMenu.Item>
				</DropdownMenu.Content>
			</DropdownMenu.Root>

			<Tooltip.Root>
				<Tooltip.Trigger class={trigger}>Dica</Tooltip.Trigger>
				<Tooltip.Content>Valores sem impostos</Tooltip.Content>
			</Tooltip.Root>

			<Popover.Root>
				<Popover.Trigger class={trigger}>Período</Popover.Trigger>
				<Popover.Content>Últimos 30 dias</Popover.Content>
			</Popover.Root>

			<ConfirmForm
				action="?/exemplo"
				label="Ação que pergunta antes"
				title="Continuar?"
				description="Neste catálogo, confirmar não faz nada."
				confirmLabel="Continuar"
			/>
		</Group>
	</Tooltip.Provider>
</CatalogSection>
