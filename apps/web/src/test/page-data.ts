/** O que toda página da empresa `atelie-lume` recebe das cargas de cima. */
export const tenantData = <P extends string>(permissions: P[] = []) => ({
	me: {
		id: '01a29fd5-236a-75ed-9575-d0b687496ed9',
		name: 'Ana',
		email: 'ana@exemplo.com',
		tenants: [],
		last_tenant: 'atelie-lume'
	},
	tenant: {
		slug: 'atelie-lume',
		name: 'Ateliê Lume',
		role: 'owner' as const,
		permissions,
		logo_updated_at: null,
		suspension: null
	}
});
