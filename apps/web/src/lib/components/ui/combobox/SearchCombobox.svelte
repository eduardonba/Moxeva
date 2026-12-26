<!--
  Campo com busca na API. Abre com os primeiros resultados e busca de novo 300 ms depois da última
  tecla. Precisa de JavaScript.
  Sair sem escolher devolve o texto da última escolha: um texto solto pareceria uma.
  Criar e tentar de novo são opções da lista, para o teclado chegar até elas.
-->
<script lang="ts" generics="O extends SearchOption">
	import { Combobox } from 'bits-ui';
	import { onDestroy, tick } from 'svelte';
	import type { HTMLInputAttributes } from 'svelte/elements';
	import { fieldControlClass } from '#lib/components/ui/input/styles.js';
	import { cn } from '#lib/utils/cn.js';
	import { latest } from '#lib/utils/latest.js';
	import type { SearchOption, SearchResult } from './index.js';

	// Não são identificadores, então nunca são o valor de uma opção.
	const CREATE = '+criar';
	const RETRY = '+repetir';
	const WAIT_MS = 300;

	let {
		search,
		onselect,
		selected = '',
		clearOnSelect = false,
		oncreate,
		createLabel = (text) => `Cadastrar ${text}`,
		emptyText,
		ref = $bindable(null),
		class: className,
		...rest
	}: Pick<
		HTMLInputAttributes,
		| 'aria-describedby'
		| 'aria-invalid'
		| 'aria-label'
		| 'aria-required'
		| 'class'
		| 'placeholder'
		| 'readonly'
	> & {
		id?: string;
		'data-focus'?: string;
		/** Sem resposta da API, devolve null. */
		search: (text: string, signal: AbortSignal) => Promise<SearchResult<O> | null>;
		onselect: (option: O) => void;
		/** Nome da escolha atual. */
		selected?: string;
		/** Esvazia o campo depois de escolher, para adicionar outro. */
		clearOnSelect?: boolean;
		/** Oferece criar o que foi digitado quando nada foi encontrado. */
		oncreate?: (text: string) => void;
		createLabel?: (text: string) => string;
		emptyText: string;
		ref?: HTMLInputElement | null;
	} = $props();

	let chosen = $derived(selected);
	let text = $derived(selected);
	let query = $state('');
	let value = $state('');
	let open = $state(false);
	/** `undefined`: buscando. `null`: não deu para buscar. */
	let result = $state.raw<SearchResult<O> | null>();

	const requests = latest(
		(typed: string, signal: AbortSignal) => search(typed, signal),
		(found) => (result = found),
		WAIT_MS
	);
	onDestroy(requests.cancel);

	const options = $derived(result?.options ?? []);
	const newName = $derived(query.trim().replace(/\s+/g, ' '));
	const status = $derived.by(() => {
		if (result === undefined) return 'Buscando…';
		if (result === null) return 'Não foi possível buscar.';
		if (options.length === 0) return emptyText;
		if (result.total <= options.length) return '';
		const total = result.total.toLocaleString('pt-BR');
		return `Mostrando ${options.length} de ${total}. Continue digitando.`;
	});

	function ask(typed: string) {
		query = typed;
		// Some na hora: Enter não pode escolher um resultado do texto antigo.
		result = undefined;
		requests.ask(typed.trim());
	}

	function setOpen(next: boolean) {
		open = next;
		if (next) return ask('');
		requests.cancel();
		text = chosen;
	}

	function type(event: Event & { currentTarget: HTMLInputElement }) {
		text = event.currentTarget.value;
		open = true;
		ask(text);
	}

	/** Enter antes de os resultados chegarem fecharia a lista e apagaria o que foi digitado. */
	function hold(event: KeyboardEvent) {
		if (event.key === 'Enter' && open && result === undefined) event.preventDefault();
	}

	async function choose(picked: string) {
		if (!picked) return;
		const typed = query;
		const option = options.find((option) => option.value === picked);
		if (option && !clearOnSelect) chosen = option.label;
		// A biblioteca escreve no campo e fecha a lista depois desta função. O que fica no campo é
		// decidido em seguida.
		text = option?.label ?? (picked === CREATE ? createLabel(newName) : 'Tentar de novo');
		await tick();
		value = '';
		text = chosen;
		if (option) onselect(option);
		else if (picked === CREATE) oncreate?.(typed.trim().replace(/\s+/g, ' '));
		else {
			text = typed;
			open = true;
			ask(typed);
		}
	}

	const itemClass =
		'flex cursor-default flex-col rounded-sm px-2 py-1.5 text-sm outline-none select-none wrap-anywhere data-highlighted:bg-selected data-highlighted:text-on-selected';
</script>

<Combobox.Root
	type="single"
	bind:value
	bind:open={() => open, setOpen}
	inputValue={text}
	allowDeselect={false}
	onValueChange={(picked) => void choose(picked)}
>
	<Combobox.Input
		bind:ref
		type="text"
		autocomplete="off"
		class={cn(fieldControlClass, 'h-9', className)}
		oninput={type}
		onkeydown={hold}
		onclick={() => !open && setOpen(true)}
		{...rest}
	/>
	<Combobox.Portal>
		<Combobox.Content
			sideOffset={4}
			class="z-50 max-h-[min(20rem,var(--bits-combobox-content-available-height))] w-(--bits-combobox-anchor-width) overflow-y-auto rounded-md border border-line bg-surface-raised p-1 text-fg shadow-popover"
		>
			{#each options as option (option.value)}
				<Combobox.Item value={option.value} label={option.label} class={itemClass}>
					{option.label}
					{#if option.hint}<span class="text-xs text-fg-muted">{option.hint}</span>{/if}
				</Combobox.Item>
			{/each}
			<!-- O leitor de tela ouve o mesmo texto fora da lista, que só pode ter opções. -->
			{#if status}
				<div class="px-2 py-1.5 text-xs text-fg-muted" aria-hidden="true">{status}</div>
			{/if}
			{#if result === null}
				<Combobox.Item value={RETRY} label="Tentar de novo" class={itemClass}>
					Tentar de novo
				</Combobox.Item>
			{:else if oncreate && newName && result && options.length === 0}
				<Combobox.Item value={CREATE} label={createLabel(newName)} class={itemClass}>
					{createLabel(newName)}
				</Combobox.Item>
			{/if}
		</Combobox.Content>
	</Combobox.Portal>
</Combobox.Root>
<span role="status" class="sr-only">{open ? status : ''}</span>
