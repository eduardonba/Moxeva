import { nameField } from './text.js';
import { z } from './zod.js';

/** Criar e renomear empresa. A API valida de novo e é ela que decide. */
export const tenantSchema = z.object({ name: nameField('Informe o nome da empresa.') });
