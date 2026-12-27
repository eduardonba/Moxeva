import type { components } from '#lib/api/schema.js';

export type Role = components['schemas']['Role'];

/** Da que mais permite para a que menos permite. */
export const ROLES = ['owner', 'admin', 'sales', 'viewer'] as const satisfies readonly Role[];

/** Nome de cada função na tela. O que ela permite quem decide é a API. */
export const ROLE_LABEL: Record<Role, string> = {
	owner: 'Dono',
	admin: 'Administrador',
	sales: 'Vendas',
	viewer: 'Leitura'
};

/** Para quem escolhe a função de outra pessoa. */
export const ROLE_HINT: Record<Role, string> = {
	owner: 'Pode tudo, inclusive convidar e remover outros Donos.',
	admin: 'Muda os dados da empresa e cuida dos membros, menos dos Donos.',
	sales:
		'Cuida dos clientes, dos orçamentos e das propostas, e usa o catálogo, sem mudar os preços dele. Não vê a lista de membros.',
	viewer: 'Só consulta, sem mudar nada. Não vê a lista de membros.'
};
