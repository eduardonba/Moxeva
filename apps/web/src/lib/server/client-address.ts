/**
 * Em produção há um proxy na frente, e o adapter-node só lê o endereço do visitante se souber em
 * qual header ele vem. Sem isso todos teriam o endereço do proxy e dividiriam os mesmos limites de
 * tentativas: uma pessoa errando a senha impediria todas de entrar. Melhor nem iniciar.
 */
export function checkAddressHeader(env: Record<string, string | undefined>): void {
	if (!env.ORIGIN?.startsWith('https:') || env.ADDRESS_HEADER?.trim()) return;
	throw new Error(
		'Defina ADDRESS_HEADER com o header em que o proxy envia o endereço do visitante (ex.: x-forwarded-for). É obrigatória quando ORIGIN usa https.'
	);
}
