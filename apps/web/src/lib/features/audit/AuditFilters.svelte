<!--
  Filtros da auditoria. É um formulário GET: funciona sem JavaScript, e um filtro novo volta às
  mais recentes, porque o ponto da lista não vai junto.
-->
<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import { buttonVariants } from '#lib/components/ui/button/variants.js';
	import { Field } from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { NativeSelect } from '#lib/components/ui/native-select/index.js';
	import { SUBJECTS, type AuditPerson } from './audit.js';
	import type { AuditQuery } from './audit-query.js';

	// Um ano pela metade, como 0202, é recusado pelo próprio navegador.
	const FIRST_DAY = '2000-01-01';
	const LAST_DAY = '2999-12-31';

	let {
		address,
		people,
		query,
		error
	}: {
		/** Endereço da auditoria, já resolvido (resolve() de $app/paths). */
		address: string;
		people: AuditPerson[];
		/** O que está aplicado. */
		query: AuditQuery;
		/** O que há de errado com a data final. */
		error?: string;
	} = $props();

	// Os campos só voltam ao que está aplicado quando isso muda.
	let person = $derived(query.person ?? '');
	let subject = $derived<string>(query.subject ?? '');
	let from = $derived(query.from ?? '');
	let to = $derived(query.to ?? '');

	const filtered = $derived(Boolean(query.person || query.subject || query.from || query.to));

	const options = $derived([
		{ value: '', label: 'Todas' },
		...people.map(({ id, name, former }) => ({
			value: id,
			label: former ? `${name} (saiu)` : name
		})),
		// Sem a lista de pessoas, a escolha não pode sumir do campo.
		...(query.person && !people.some(({ id }) => id === query.person)
			? [{ value: query.person, label: 'Pessoa escolhida' }]
			: [])
	]);

	function clear() {
		person = '';
		subject = '';
		from = '';
		to = '';
	}
</script>

<form
	method="GET"
	action={address}
	role="search"
	data-sveltekit-reset="false"
	class="flex flex-wrap items-start gap-3"
>
	<div class="min-w-0 grow basis-full sm:max-w-64 sm:basis-48">
		<Field label="Pessoa">
			{#snippet children(control)}
				<NativeSelect {...control} name="pessoa" {options} bind:value={person} />
			{/snippet}
		</Field>
	</div>
	<div class="grow basis-full sm:w-40 sm:grow-0 sm:basis-auto">
		<Field label="Assunto">
			{#snippet children(control)}
				<NativeSelect
					{...control}
					name="assunto"
					options={[{ value: '', label: 'Todos' }, ...SUBJECTS]}
					bind:value={subject}
				/>
			{/snippet}
		</Field>
	</div>
	<div class="grow basis-32 sm:w-40 sm:grow-0 sm:basis-auto">
		<Field label="De">
			{#snippet children(control)}
				<Input
					{...control}
					type="date"
					name="de"
					min={FIRST_DAY}
					max={LAST_DAY}
					bind:value={from}
				/>
			{/snippet}
		</Field>
	</div>
	<div class="grow basis-32 sm:w-40 sm:grow-0 sm:basis-auto">
		<Field label="Até" {error}>
			{#snippet children(control)}
				<Input {...control} type="date" name="ate" min={FIRST_DAY} max={LAST_DAY} bind:value={to} />
			{/snippet}
		</Field>
	</div>
	<!-- Na linha dos campos, e não na dos rótulos: uma mensagem de erro não pode empurrar os botões. -->
	<div class="flex gap-3 sm:pt-6.5">
		<Button type="submit">Filtrar</Button>
		{#if filtered}
			<!-- eslint-disable svelte/no-navigation-without-resolve -- address vem resolvido do chamador -->
			<a href={address} class={buttonVariants({ variant: 'ghost' })} onclick={clear}>Limpar</a>
			<!-- eslint-enable svelte/no-navigation-without-resolve -->
		{/if}
	</div>
</form>
