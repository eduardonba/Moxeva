import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { inviteSchema, type Invite } from '#lib/schemas/invitation.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import Page from './+page.svelte';

const NOW = '2026-12-24T12:00:00Z';
const member = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed4',
	name: 'Bia',
	email: 'bia@exemplo.com',
	role: 'sales' as const,
	is_self: false,
	manageable: true,
	joined_at: NOW
};
const invitation = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed5',
	email: 'caio@exemplo.com',
	role: 'viewer' as const,
	invited_by: 'Ana',
	expires_at: '2026-12-31T12:00:00Z',
	expired: false,
	manageable: true
};

interface Options {
	permissions?: ('members.read' | 'members.manage')[];
	invitations?: (typeof invitation)[];
	total?: number;
	planNotice?: string;
	result?: { place: 'pessoas' | 'convites'; notice: { kind: 'error'; text: string } };
}

const renderPage = ({
	permissions = ['members.read', 'members.manage'],
	invitations = [invitation],
	total = 1,
	planNotice,
	result
}: Options = {}) =>
	render(Page, {
		data: {
			me: {
				id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
				name: 'Ana',
				email: 'ana@exemplo.com',
				tenants: [],
				last_tenant: 'atelie-lume'
			},
			tenant: {
				slug: 'atelie-lume',
				name: 'Ateliê Lume',
				role: 'owner',
				permissions,
				logo_updated_at: null,
				suspension: null
			},
			form: defaults<Invite, FormMessage>(zod4(inviteSchema)),
			members: {
				items: [member],
				page: 1,
				page_size: 25,
				total,
				assignable_roles: ['owner', 'admin', 'sales', 'viewer']
			},
			invitations,
			planNotice,
			now: Date.parse(NOW)
		},
		params: { slug: 'atelie-lume' },
		form: (result ?? null) as never
	});

const region = (name: string) => page.getByRole('region', { name });

describe('/t/[slug]/membros', () => {
	it('quem gerencia convida, vê os convites e as pessoas', async () => {
		await renderPage();
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveTextContent('Membros');
		expect(document.title).toBe('Ateliê Lume: membros — Moxeva');
		await expect.element(region('Convidar').getByRole('textbox')).toBeVisible();
		await expect.element(region('Convites em aberto').getByRole('listitem')).toBeVisible();
		await expect.element(region('Pessoas').getByRole('listitem')).toBeVisible();
	});

	it('perto do limite do plano, avisa junto do convite', async () => {
		await renderPage({ planNotice: 'Resta 1 vaga para convidar no plano Profissional.' });
		const notice = region('Convidar').getByRole('note');
		await expect.element(notice).toMatchTextContent(/^Resta 1 vaga/);
		await expect
			.element(notice.getByRole('link', { name: 'Ver plano e uso' }))
			.toHaveAttribute('href', '/t/atelie-lume/configuracoes/plano');
		await expect.element(page.getByRole('button', { name: 'Enviar convite' })).toBeEnabled();
	});

	it('quem só lê não tem o formulário', async () => {
		await renderPage({ permissions: ['members.read'] });
		await expect.element(region('Pessoas')).toBeVisible();
		expect(region('Convidar').query()).toBeNull();
	});

	it('sem convites em aberto, a parte deles não aparece', async () => {
		await renderPage({ invitations: [] });
		await expect.element(region('Pessoas')).toBeVisible();
		expect(region('Convites em aberto').query()).toBeNull();
	});

	it('25 pessoas cabem em uma página, sem paginação', async () => {
		await renderPage({ total: 25 });
		await expect.element(region('Pessoas')).toBeVisible();
		expect(page.getByRole('navigation').query()).toBeNull();
	});

	it('com 26, a segunda página é um link', async () => {
		await renderPage({ total: 26 });
		await expect
			.element(page.getByRole('link', { name: 'Página 2' }))
			.toHaveAttribute('href', '/t/atelie-lume/membros?pagina=2');
	});

	it.each(['Pessoas', 'Convites em aberto'])('uma recusa aparece em %s', async (name) => {
		const text = 'Isto não existe mais ou você não tem mais acesso.';
		const place = name === 'Pessoas' ? 'pessoas' : 'convites';
		await renderPage({ result: { place, notice: { kind: 'error', text } } });
		await expect.element(region(name).getByRole('alert')).toHaveTextContent(text);
		expect(page.getByRole('alert').elements()).toHaveLength(1);
	});

	// O último convite cancelado leva a parte dele junto, com o aviso dentro.
	it('a recusa de um convite que já sumiu da lista ainda aparece', async () => {
		const text = 'Isto não existe mais ou você não tem mais acesso.';
		await renderPage({
			invitations: [],
			result: { place: 'convites', notice: { kind: 'error', text } }
		});
		await expect.element(page.getByRole('alert')).toHaveTextContent(text);
	});
});
