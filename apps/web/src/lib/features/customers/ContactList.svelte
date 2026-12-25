<!-- Pessoas com quem se fala num cliente. Quem pode mudar clientes também muda os contatos. -->
<script lang="ts">
	import type { SuperValidated } from 'sveltekit-superforms';
	import type { ActionResult } from '$app/forms';
	import type { components } from '#lib/api/schema.js';
	import { ConfirmForm } from '#lib/components/ui/confirm-form/index.js';
	import type { ContactData } from '#lib/schemas/customer.js';
	import type { FormMessage } from '#lib/utils/api-form.js';
	import ContactForm from './ContactForm.svelte';
	import ContactLinks from './ContactLinks.svelte';

	type Form = SuperValidated<ContactData, FormMessage>;

	let {
		contacts,
		forms,
		newForm,
		canWrite,
		onresult
	}: {
		contacts: components['schemas']['Contact'][];
		/** O formulário de cada contato, com o mesmo identificador. */
		forms: Form[];
		newForm: Form;
		canWrite: boolean;
		onresult?: (result: ActionResult) => void;
	} = $props();

	const MAX_CONTACTS = 10;
	const rows = $derived(
		contacts.map((contact) => ({ contact, form: forms.find(({ id }) => id === contact.id) }))
	);
</script>

{#if contacts.length}
	<ul class="divide-y divide-line rounded-lg border border-line bg-surface">
		{#each rows as { contact, form } (contact.id)}
			<li class="flex flex-col gap-2 px-4 py-3 text-sm">
				<div class="flex min-w-0 flex-col gap-0.5">
					<p class="truncate font-medium" title={contact.name}>{contact.name}</p>
					{#if contact.role}
						<p class="truncate text-fg-muted" title={contact.role}>{contact.role}</p>
					{/if}
					<ContactLinks email={contact.email} phone={contact.phone} />
				</div>
				{#if canWrite && form}
					<ContactForm data={form} action="?/editar-contato" id={contact.id} submitLabel="Salvar">
						{#snippet title()}Editar <span class="sr-only">{contact.name}</span>{/snippet}
						<ConfirmForm
							action="?/remover-contato"
							fields={{ id: contact.id }}
							label="Remover"
							accessibleLabel="Remover {contact.name}"
							title="Remover {contact.name}?"
							description="O contato sai deste cliente. Não dá para desfazer."
							confirmLabel="Remover contato"
							size="sm"
							{onresult}
						/>
					</ContactForm>
				{/if}
			</li>
		{/each}
	</ul>
{:else}
	<p class="text-sm text-fg-muted">Nenhum contato cadastrado.</p>
{/if}

{#if canWrite}
	{#if contacts.length < MAX_CONTACTS}
		<div class="text-sm">
			<ContactForm data={newForm} action="?/contato" submitLabel="Adicionar">
				{#snippet title()}Adicionar contato{/snippet}
			</ContactForm>
		</div>
	{:else}
		<p class="text-sm text-fg-muted">
			Este cliente já tem {MAX_CONTACTS} contatos, o máximo por enquanto. Para adicionar outro, remova
			um.
		</p>
	{/if}
{/if}
