/**
 * Zod do projeto: todo schema importa `z` daqui. É a versão mini, com a mesma validação e 19 KB
 * a menos no navegador. Por padrão o Zod 4 compila validadores com `new Function`, que a CSP
 * bloqueia e registra como violação; `jitless` desliga isso.
 */
import * as z from 'zod/mini';

z.config({ jitless: true });

export { z };
