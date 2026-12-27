/** Dados da empresa que aparecem nas propostas, e as condições com que elas começam. */
import type { components } from '#lib/api/schema.js';
import { formatDocument } from '#lib/utils/document.js';
import { addressFields, toAddress, toAddressForm } from './address.js';
import {
	documentField,
	longText,
	optionalEmail,
	optionalText,
	phoneField
} from './record-fields.js';
import { z } from './zod.js';

type TenantProfile = components['schemas']['TenantProfile'];

export const profileSchema = z.object({
	legal_name: optionalText(120),
	document: documentField,
	email: optionalEmail,
	phone: phoneField,
	...addressFields,
	proposal_terms: longText(10_000)
});

export type ProfileData = z.output<typeof profileSchema>;

export const toProfileBody = (data: ProfileData): TenantProfile => ({
	legal_name: data.legal_name || null,
	document: data.document || null,
	email: data.email || null,
	phone: data.phone || null,
	address: toAddress(data),
	proposal_terms: data.proposal_terms || null
});

export const toProfileForm = (profile: TenantProfile): ProfileData => ({
	legal_name: profile.legal_name ?? '',
	document: formatDocument(profile.document ?? ''),
	email: profile.email ?? '',
	phone: profile.phone ?? '',
	...toAddressForm(profile.address),
	proposal_terms: profile.proposal_terms ?? ''
});
