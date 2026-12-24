import { ROLES, type Role } from '#lib/features/tenants/roles.js';
import { emailField } from './text.js';
import { z } from './zod.js';

export type Invite = { email: string; role: Role };

/** Convite para uma empresa. Quais funções a pessoa pode dar quem decide é a API. */
export const inviteSchema = z.object({
	email: emailField('Informe o e-mail.'),
	// A função que menos permite: quem envia sem escolher não dá poder sem querer.
	role: z._default(z.enum(ROLES, 'Escolha uma das funções.'), 'viewer' satisfies Role)
});
