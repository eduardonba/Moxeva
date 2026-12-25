<!-- E-mail e telefone que abrem o programa de e-mail e o de ligações. -->
<script lang="ts">
	import { telHref } from '#lib/utils/phone.js';

	let { email, phone }: { email: string | null; phone: string | null } = $props();

	const links = $derived(
		[
			{ text: email, href: email && `mailto:${encodeURIComponent(email).replace('%40', '@')}` },
			{ text: phone, href: phone && telHref(phone) }
		].filter(({ text }) => text)
	);
</script>

<!-- eslint-disable svelte/no-navigation-without-resolve -- mailto: e tel: não são rotas do site -->
<!-- Pela posição: o mesmo texto pode ter sido digitado nos dois campos. -->
{#each links as { text, href }, position (position)}
	{#if href}
		<a
			{href}
			class="inline-flex min-h-6 items-center self-start break-all text-link hover:underline"
		>
			{text}
		</a>
	{:else}
		<span class="break-all">{text}</span>
	{/if}
{/each}
