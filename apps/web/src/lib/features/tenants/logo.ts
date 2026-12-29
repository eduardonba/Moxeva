import type { components } from '#lib/api/schema.js';

type Tenant = Pick<components['schemas']['TenantDetails'], 'slug' | 'logo_updated_at'>;

/** O mesmo limite da API. */
const MAX_BYTES = 1_048_576;
const TYPES = ['image/png', 'image/jpeg'];

export const MISSING_LOGO = 'Escolha uma imagem.';
export const LOGO_TOO_BIG = 'A imagem passa de 1 MB. Use uma menor.';
export const isTooBig = (file: File): boolean => file.size > MAX_BYTES;

/** O que há de errado com o arquivo, antes de enviar. Quem confere o conteúdo dele é a API. */
export function checkLogo(file: File | undefined): string | undefined {
	if (!file?.size) return MISSING_LOGO;
	if (!TYPES.includes(file.type)) return 'Use uma imagem PNG ou JPEG.';
	return isTooBig(file) ? LOGO_TOO_BIG : undefined;
}

/** Endereço da logo, para quem é da empresa. Muda a cada troca, e a nova aparece na hora. */
export const logoUrl = ({ slug, logo_updated_at: changed }: Tenant): string | undefined =>
	changed ? `/api/v1/t/${slug}/logo?v=${encodeURIComponent(changed)}` : undefined;
