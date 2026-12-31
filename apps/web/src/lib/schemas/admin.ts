import { z } from './zod.js';

/** A senha da conta, de novo, para abrir a administração do Moxeva. */
export const adminPasswordSchema = z.object({
	password: z.string().check(z.minLength(1, 'Informe sua senha.'))
});
