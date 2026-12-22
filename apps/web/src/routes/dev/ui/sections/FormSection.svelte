<script lang="ts">
	import FloppyDisk from 'phosphor-svelte/lib/FloppyDisk';
	import Plus from 'phosphor-svelte/lib/Plus';
	import Trash from 'phosphor-svelte/lib/Trash';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { MoneyInput } from '#lib/components/ui/money-input/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import CatalogSection from './CatalogSection.svelte';
	import Group from './Group.svelte';

	let price = $state<string | null>('1234.50');
	let priceInvalid = $state(false);
</script>

<CatalogSection id="formulario" title="Formulário" description="Botões, campos e valores em reais.">
	<Group title="Botões">
		<Button variant="primary"><Icon icon={Plus} size="sm" />Novo cliente</Button>
		<Button>Cancelar</Button>
		<Button variant="ghost">Ver detalhes</Button>
		<Button variant="danger"><Icon icon={Trash} size="sm" />Excluir</Button>
	</Group>
	<Group title="Estados e tamanhos">
		<Button variant="primary" disabled>Desabilitado</Button>
		<Button variant="primary" loading>Salvando</Button>
		<Button size="sm">Pequeno</Button>
		<Button size="icon" variant="ghost" aria-label="Salvar">
			<Icon icon={FloppyDisk} size="md" />
		</Button>
	</Group>
	<Group title="Campos">
		<div class="grid w-full gap-4 sm:grid-cols-2">
			<Field label="Nome do cliente" required>
				{#snippet children(control)}<Input {...control} placeholder="Ex.: Ateliê Lume" />{/snippet}
			</Field>
			<Field label="E-mail" description="Usado para enviar propostas.">
				{#snippet children(control)}<Input {...control} type="email" />{/snippet}
			</Field>
			<Field label="CNPJ" error="Informe os 14 dígitos.">
				{#snippet children(control)}<Input {...control} value="12.345.678" />{/snippet}
			</Field>
			<Field label="Código interno" description="Gerado pelo sistema.">
				{#snippet children(control)}<Input {...control} value="CLI-0042" disabled />{/snippet}
			</Field>
			<Field
				label="Preço"
				description="Em reais, com vírgula nos centavos."
				error={priceInvalid ? 'Digite um valor como 1.234,56.' : undefined}
			>
				{#snippet children(control)}
					<MoneyInput {...control} bind:value={price} bind:invalid={priceInvalid} />
				{/snippet}
			</Field>
			<Field label="Observações">
				{#snippet children(control)}<Textarea {...control} rows={3} />{/snippet}
			</Field>
		</div>
	</Group>
</CatalogSection>
