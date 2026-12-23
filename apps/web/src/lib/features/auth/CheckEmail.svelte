<!--
  Depois de pedir um link. O texto não confirma se existe conta com o endereço: quem testa
  e-mails de outras pessoas veria a diferença.
-->
<script lang="ts">
	import AuthCard from './AuthCard.svelte';

	let { text, email, href }: { text: string; email: string; href: string } = $props();
</script>

<AuthCard title="Confira seu e-mail">
	<div class="flex flex-col gap-4 text-sm" role="status">
		<p>{text}</p>
		<p class="font-medium break-all">{email}</p>
		<p class="text-fg-muted">
			Não chegou? Olhe a caixa de spam antes de pedir outro. Depois de 3 pedidos, é preciso esperar
			uma hora.
		</p>
	</div>
	<!-- Recarrega para limpar o formulário, com ou sem JavaScript. -->
	<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
	<a {href} data-sveltekit-reload class="text-sm font-medium text-link hover:underline">
		Usar outro e-mail
	</a>
</AuthCard>
