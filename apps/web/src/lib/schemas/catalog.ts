import type { components } from '#lib/api/schema.js';
import {
	longText,
	moneyField,
	optionalText,
	requiredText,
	revisionField
} from './record-fields.js';
import { z } from './zod.js';

type Schemas = components['schemas'];

export const CATALOG_KINDS = [
	'product',
	'service'
] as const satisfies readonly Schemas['CatalogKind'][];

export const catalogSchema = z.object({
	kind: z._default(z.enum(CATALOG_KINDS, 'Escolha Produto ou Serviço.'), 'product'),
	code: optionalText(40),
	name: requiredText(120, 'Informe o nome.'),
	description: longText(500),
	unit: requiredText(12, 'Informe a unidade.'),
	unit_price: moneyField('Informe o preço.'),
	revision: revisionField
});

export type CatalogData = z.output<typeof catalogSchema>;

/** Para a API, campo vazio é `null`. */
export const toCatalogBody = (data: CatalogData): Schemas['CatalogItemInput'] => ({
	kind: data.kind,
	code: data.code || null,
	name: data.name,
	description: data.description || null,
	unit: data.unit,
	unit_price: data.unit_price
});
