<!--
  Rótulo + controle + descrição + erro, com os atributos de acessibilidade ligados.
  O controle recebe { id, describedBy, invalid } e espalha no input. A Etapa 4 liga ao Superforms.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Label } from '#lib/components/ui/label/index.js';

	export type FieldControl = {
		id: string;
		'aria-describedby': string | undefined;
		'aria-invalid': 'true' | undefined;
		'aria-required': 'true' | undefined;
	};

	const generatedId = $props.id();

	let {
		label,
		description,
		error,
		required = false,
		id = generatedId,
		children
	}: {
		label: string;
		description?: string;
		error?: string;
		required?: boolean;
		id?: string;
		children: Snippet<[FieldControl]>;
	} = $props();

	const descriptionId = $derived(`${id}-description`);
	const errorId = $derived(`${id}-error`);
	const describedBy = $derived(
		[description && descriptionId, error && errorId].filter(Boolean).join(' ') || undefined
	);
	const control = $derived<FieldControl>({
		id,
		'aria-describedby': describedBy,
		'aria-invalid': error ? 'true' : undefined,
		'aria-required': required ? 'true' : undefined
	});
</script>

<div class="flex flex-col gap-1.5">
	<Label for={id}>
		{label}
		{#if required}<span class="text-danger-fg" aria-hidden="true">*</span>{/if}
	</Label>
	{@render children(control)}
	{#if description}
		<p id={descriptionId} class="text-xs text-fg-muted">{description}</p>
	{/if}
	{#if error}
		<p id={errorId} class="text-xs text-danger-fg">{error}</p>
	{/if}
</div>
