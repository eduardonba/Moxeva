import type { components } from '#lib/api/schema.js';

export type Role = components['schemas']['Role'];

/** Nome de cada função na tela. O que ela permite quem decide é a API. */
export const ROLE_LABEL: Record<Role, string> = {
	owner: 'Dono',
	admin: 'Administrador',
	sales: 'Vendas',
	viewer: 'Leitura'
};
