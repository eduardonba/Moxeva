<!-- Os dados da empresa só para ler, quando ela está suspensa e os formulários não aparecem. -->
<script lang="ts">
	import type { components } from '#lib/api/schema.js';
	import { addressLines } from '#lib/features/customers/customer.js';
	import Detail from '#lib/features/records/Detail.svelte';
	import { toAddress } from '#lib/schemas/address.js';
	import type { ProfileData } from '#lib/schemas/profile.js';
	import { logoUrl } from './logo.js';

	let {
		tenant,
		profile
	}: { tenant: components['schemas']['TenantDetails']; profile: ProfileData } = $props();

	const logo = $derived(logoUrl(tenant));
	const lines = $derived.by(() => {
		const address = toAddress(profile);
		return address ? addressLines(address).join('\n') : '';
	});
	const details = $derived([
		{ label: 'Nome da empresa', value: tenant.name },
		{ label: 'Endereço no site', value: `/t/${tenant.slug}` },
		{ label: 'Razão social', value: profile.legal_name },
		{ label: 'CPF ou CNPJ', value: profile.document },
		{ label: 'E-mail', value: profile.email },
		{ label: 'Telefone', value: profile.phone },
		{ label: 'Endereço', value: lines },
		{ label: 'Condições padrão', value: profile.proposal_terms }
	]);
</script>

{#if logo}
	<!-- Sempre clara, como a folha da proposta e o PDF. -->
	<div data-theme="light" class="self-start rounded-md border border-line bg-surface p-4">
		<img
			src={logo}
			alt="Logo de {tenant.name}"
			class="max-h-16 max-w-48 object-contain object-left"
		/>
	</div>
{/if}
<dl class="grid max-w-3xl gap-4 text-sm sm:grid-cols-2">
	{#each details as { label, value } (label)}
		{#if value}<Detail {label}>{value}</Detail>{/if}
	{/each}
</dl>
