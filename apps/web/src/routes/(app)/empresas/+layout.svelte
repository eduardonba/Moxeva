<script lang="ts">
	import AccountShell from '#lib/features/account/AccountShell.svelte';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();
</script>

<AccountShell name={data.me.name} email={data.me.email}>{@render children()}</AccountShell>
