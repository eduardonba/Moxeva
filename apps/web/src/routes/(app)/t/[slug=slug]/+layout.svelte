<!-- Área de uma empresa. -->
<script lang="ts">
	import { page } from '$app/state';
	import { AppShell } from '#lib/components/layout/index.js';
	import UserMenu from '#lib/features/account/UserMenu.svelte';
	import { tenantNav } from '#lib/features/tenants/nav.js';
	import SuspendedNotice from '#lib/features/tenants/SuspendedNotice.svelte';
	import TenantSwitcher from '#lib/features/tenants/TenantSwitcher.svelte';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();
</script>

<AppShell nav={tenantNav(data.tenant)} currentPath={page.url.pathname}>
	{#snippet tenant()}
		<TenantSwitcher current={data.tenant} tenants={data.me.tenants} />
	{/snippet}
	{#snippet user()}
		<UserMenu name={data.me.name} email={data.me.email} />
	{/snippet}
	{#if data.tenant.suspension}<SuspendedNotice suspension={data.tenant.suspension} />{/if}
	{@render children()}
</AppShell>
