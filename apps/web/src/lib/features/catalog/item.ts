import type { components } from '#lib/api/schema.js';
import { CATALOG_KINDS, type CatalogData } from '#lib/schemas/catalog.js';
import type { DescribedField } from '#lib/utils/api-form.js';
import { formatCurrency } from '#lib/utils/format.js';
import { parseMoneyInput } from '#lib/utils/money.js';

type Schemas = components['schemas'];
export type CatalogItem = Schemas['CatalogItem'];

export const KIND_LABEL: Record<Schemas['CatalogKind'], string> = {
	product: 'Produto',
	service: 'Serviço'
};

export const KIND_OPTIONS = CATALOG_KINDS.map((value) => ({ value, label: KIND_LABEL[value] }));

/** Item da API como nos campos da tela. */
export const toCatalogForm = (item: CatalogItem): CatalogData => ({
	kind: item.kind,
	code: item.code ?? '',
	name: item.name,
	description: item.description ?? '',
	unit: item.unit,
	unit_price: item.unit_price,
	revision: item.revision
});

/** Cada campo como a pessoa o lê, para mostrar o que mudou. */
export const describeItem = (data: CatalogData): DescribedField[] => [
	{ label: 'Tipo', value: KIND_LABEL[data.kind] },
	{ label: 'Nome', value: data.name },
	{ label: 'Código', value: data.code },
	{ label: 'Unidade', value: data.unit },
	{
		label: 'Preço',
		value: parseMoneyInput(data.unit_price) === null ? '' : formatCurrency(data.unit_price)
	},
	{ label: 'Descrição', value: data.description }
];
