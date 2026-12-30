<!-- O que uma empresa nova faz primeiro. Quem só lê vê os passos, sem os botões. -->
<script lang="ts">
	import CheckCircle from 'phosphor-svelte/lib/CheckCircle';
	import CircleDashed from 'phosphor-svelte/lib/CircleDashed';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Icon } from '#lib/components/ui/icon/index.js';

	let {
		hasCustomer,
		canCustomer,
		canBudget,
		newCustomer,
		newBudget
	}: {
		hasCustomer: boolean;
		canCustomer: boolean;
		canBudget: boolean;
		/** Endereços já resolvidos (resolve() de $app/paths). */
		newCustomer: string;
		newBudget: string;
	} = $props();

	const steps = $derived([
		{
			title: 'Cadastre um cliente',
			description: 'Nome e um contato já bastam.',
			done: hasCustomer,
			action: canCustomer ? { label: 'Cadastrar cliente', href: newCustomer } : undefined
		},
		{
			title: 'Monte o primeiro orçamento',
			description: 'Depois de salvo, ele vira uma proposta para enviar ao cliente.',
			// Os passos só aparecem enquanto não há nenhum.
			done: false,
			action: canBudget ? { label: 'Novo orçamento', href: newBudget } : undefined
		}
	]);
	/** O próximo passo é o que chama atenção. */
	const next = $derived(steps.findIndex(({ done }) => !done));
</script>

<section aria-labelledby="proximos-passos" class="flex max-w-3xl flex-col gap-3">
	<h2 id="proximos-passos" class="font-semibold">Próximos passos</h2>
	<ol class="flex flex-col rounded-lg border border-line bg-surface">
		{#each steps as { title, description, done, action }, position (title)}
			<li
				class="flex flex-wrap items-center justify-between gap-3 border-line p-4 not-first:border-t"
			>
				<div class="flex min-w-0 gap-3">
					<Icon
						icon={done ? CheckCircle : CircleDashed}
						size="md"
						class={done ? 'mt-px text-success-fg' : 'mt-px text-fg-muted'}
					/>
					<div class="flex min-w-0 flex-col gap-0.5 text-sm">
						<p class="font-medium">{title}</p>
						<p class="text-fg-muted">{done ? 'Feito.' : description}</p>
					</div>
				</div>
				{#if action && !done}
					<Button variant={position === next ? 'primary' : 'secondary'} href={action.href}>
						{action.label}
					</Button>
				{/if}
			</li>
		{/each}
	</ol>
</section>
