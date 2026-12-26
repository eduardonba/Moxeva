<!--
  Começo de um orçamento: cliente e título. Quem ainda não é cliente é cadastrado aqui mesmo, só com
  o nome. O cadastro termina antes de o orçamento ser enviado: se o envio falhar, tentar de novo usa
  o mesmo cliente. Sem JavaScript, só funciona com o cliente já escolhido.
-->
<script lang="ts">
	import { onMount, tick } from 'svelte';
	import type { SuperValidated } from 'sveltekit-superforms';
	import { callApi } from '#lib/api/browser.js';
	import type { components } from '#lib/api/schema.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import { KIND_OPTIONS } from '#lib/features/customers/customer.js';
	import { newBudgetSchema, type NewBudgetData } from '#lib/schemas/budget.js';
	import type { CustomerData } from '#lib/schemas/customer.js';
	import { apiForm, type FormMessage } from '#lib/utils/api-form.js';
	import CustomerPicker from './CustomerPicker.svelte';

	let {
		data,
		slug,
		customer,
		canAddCustomer,
		cancelHref,
		customersHref
	}: {
		data: SuperValidated<NewBudgetData, FormMessage>;
		slug: string;
		/** Já escolhido, quando a pessoa vem da página dele. */
		customer: { id: string; name: string } | undefined;
		canAddCustomer: boolean;
		/** Endereços já resolvidos (resolve() de $app/paths). */
		cancelHref: string;
		customersHref: string;
	} = $props();

	// O formulário nasce com os dados da carga e depois se atualiza sozinho.
	// svelte-ignore state_referenced_locally
	const { form, errors, message, submitting, enhance } = apiForm(data, newBudgetSchema);

	// svelte-ignore state_referenced_locally
	let customerName = $state(customer?.name ?? '');
	/** Nome de quem vai ser cadastrado, enquanto falta dizer se é pessoa ou empresa. */
	let newName = $state('');
	let adding = $state(false);
	let addError = $state('');
	let title = $state<HTMLInputElement | null>(null);
	let kinds = $state<HTMLElement>();

	let mounted = $state(false);
	onMount(() => {
		mounted = true;
	});

	function choose(chosen: { id: string; name: string }) {
		customerName = chosen.name;
		$form.customer_id = chosen.id;
		newName = '';
	}

	async function offer(name: string) {
		newName = name;
		addError = '';
		await tick();
		kinds?.querySelector('button')?.focus();
	}

	async function add(kind: CustomerData['kind']) {
		if (adding) return;
		adding = true;
		addError = '';
		const result = await callApi<components['schemas']['CustomerDetails']>(`/t/${slug}/customers`, {
			method: 'POST',
			body: {
				kind,
				name: newName,
				document: null,
				email: null,
				phone: null,
				address: null,
				notes: null
			}
		});
		adding = false;
		if (!result.ok) {
			addError =
				result.reason === 'signed-out'
					? 'Sua sessão terminou. Recarregue a página para entrar de novo.'
					: (Object.values(result.fields)[0] ?? result.message);
			return;
		}
		choose(result.data);
		await tick();
		title?.focus();
	}
</script>

<form
	method="POST"
	{@attach enhance}
	novalidate
	autocomplete="off"
	class="flex max-w-2xl flex-col gap-6"
>
	<FormAlert message={$message} />
	{#if !customer}
		<noscript>
			<Alert.Root variant="warning">
				<Alert.Description>
					Para buscar o cliente aqui, o navegador precisa de JavaScript. Sem ele,
					<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
					<a href={customersHref} class="font-medium underline underline-offset-2">
						abra o cliente
					</a>
					e use “Novo orçamento”.
				</Alert.Description>
			</Alert.Root>
		</noscript>
	{/if}

	<div class="flex flex-col gap-3">
		<Field label="Cliente" required error={$errors.customer_id?.[0]}>
			{#snippet children(control)}
				<CustomerPicker
					{...control}
					{slug}
					selected={customerName}
					readonly={!mounted}
					onselect={choose}
					oncreate={canAddCustomer ? offer : undefined}
				/>
			{/snippet}
		</Field>
		<input type="hidden" name="customer_id" value={$form.customer_id} />
		{#if newName}
			<div
				role="group"
				aria-labelledby="cadastrar-como"
				bind:this={kinds}
				class="flex flex-col gap-3 rounded-md border border-line p-4"
			>
				<p id="cadastrar-como" class="text-sm font-medium wrap-anywhere">
					Cadastrar {newName} como
				</p>
				{#if addError}
					<Alert.Root variant="danger">
						<Alert.Description>{addError}</Alert.Description>
					</Alert.Root>
				{/if}
				<!-- Só o nome basta; o resto se completa depois, no cadastro. -->
				<div class="flex flex-wrap gap-3">
					{#each KIND_OPTIONS as { value, label } (value)}
						<Button disabled={adding} onclick={() => add(value)}>{label}</Button>
					{/each}
					<Button variant="ghost" disabled={adding} onclick={() => (newName = '')}>Desistir</Button>
				</div>
			</div>
		{/if}
	</div>

	<Field
		label="Título"
		required
		description="Diz do que se trata. O cliente também vai ler."
		error={$errors.title?.[0]}
	>
		{#snippet children(control)}
			<Input {...control} name="title" bind:ref={title} bind:value={$form.title} />
		{/snippet}
	</Field>

	<div class="flex flex-wrap gap-3">
		<Button type="submit" variant="primary" loading={$submitting}>Continuar</Button>
		<Button href={cancelHref} variant="ghost">Cancelar</Button>
	</div>
</form>
