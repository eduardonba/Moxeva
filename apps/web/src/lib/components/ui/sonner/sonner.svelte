<!--
  Toaster do svelte-sonner, montado uma vez no layout raiz. As cores vêm dos tokens por
  variáveis CSS em layout.css (sem atributo style), então seguem o tema claro/escuro.
-->
<script lang="ts">
	import { Toaster as Sonner, type ToasterProps } from 'svelte-sonner';

	let props: ToasterProps = $props();
</script>

<Sonner
	position="bottom-right"
	closeButton
	toastOptions={{
		classes: {
			toast: 'font-sans text-sm',
			description: 'text-fg-muted'
		}
	}}
	{...props}
/>
