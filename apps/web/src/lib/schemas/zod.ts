/**
 * Zod do projeto: todo schema importa `z` daqui. Por padrão o Zod 4 compila validadores com
 * `new Function`, que a CSP bloqueia e registra como violação; `jitless` desliga isso.
 */
import { z } from 'zod';

z.config({ jitless: true });

export { z };
