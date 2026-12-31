/**
 * Onde o servidor pergunta a si mesmo se quem pede administra o Moxeva. Nenhuma rota tem este nome:
 * para quem vem de fora, é um endereço que não existe, e é para ele que `reroute` manda os outros.
 */
export const ADMIN_GATE = '/_administra';
