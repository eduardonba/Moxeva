import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { FREE, PLANS, subscriptionTo, TEAM } from '#lib/features/billing/plan.fixture.js';
import { tenantData } from '../../../../../../test/page-data.js';
import type { PageProps } from './$types';
import Page from './+page.svelte';

const NOTICE = 'Assinatura de demonstração. Nada será cobrado.';

const show = (
	subscription = subscriptionTo(FREE),
	{ owner = true, form = null }: { owner?: boolean; form?: PageProps['form'] } = {}
) =>
	render(Page, {
		data: {
			...tenantData(owner ? ['billing.manage'] : []),
			plans: PLANS,
			subscription
		},
		params: { slug: 'atelie-lume' },
		form
	});
const button = (name: string) => page.getByRole('button', { name, exact: true });

describe('/t/[slug]/configuracoes/plano', () => {
	it('diz o plano, o uso, que nada é cobrado e o que é provisório', async () => {
		await show();
		expect(document.title).toBe('Ateliê Lume: plano — Moxeva');
		await expect.element(page.getByText('A empresa está no plano Grátis.')).toBeVisible();
		await expect.element(page.getByText(NOTICE).first()).toBeVisible();
		await expect.element(page.getByRole('heading', { name: 'Uso' })).toBeVisible();
		await expect
			.element(
				page.getByText(
					'Os preços são provisórios. Cada empresa guarda até 10.000 clientes, contando os arquivados.'
				)
			)
			.toBeVisible();
		await expect.element(page.getByText('Só um Dono pode mudar de plano.')).not.toBeInTheDocument();
	});

	it('quem não é Dono vê tudo, sem os botões', async () => {
		await show(subscriptionTo(TEAM, {}, FREE), { owner: false });
		await expect.element(page.getByText('Só um Dono pode mudar de plano.')).toBeVisible();
		await expect.element(page.getByText('A empresa passa ao Grátis em 01/02/2027.')).toBeVisible();
		await expect.element(page.getByText(NOTICE)).toBeVisible();
		expect(page.getByRole('button').elements()).toHaveLength(0);
	});

	it('com a troca marcada, dá para desistir', async () => {
		await show(subscriptionTo(TEAM, {}, FREE));
		const form = button('Continuar no Equipe').element().closest('form')!;
		expect(form.getAttribute('action')).toBe('?/desistir');
	});

	it('sem JavaScript, a pergunta de descer vem na página', async () => {
		await show(subscriptionTo(TEAM, { members: 3 }), {
			form: { place: 'plano', confirming: 'free' }
		});
		await expect.element(page.getByText('Mudar para o Grátis?')).toBeVisible();
		await expect.element(page.getByText(/Ela tem 3 pessoas/)).toBeVisible();
		const form = button('Mudar em 01/02/2027').element().closest('form')!;
		expect(Object.fromEntries(new FormData(form))).toEqual({ plan: 'free', confirmado: 'sim' });
		await expect
			.element(page.getByRole('link', { name: 'Cancelar' }))
			.toHaveAttribute('href', '/t/atelie-lume/configuracoes/plano');
	});

	it('um plano que não existe não abre pergunta', async () => {
		await show(undefined, { form: { place: 'plano', confirming: '<b>x</b>' } });
		expect(page.getByRole('link', { name: 'Cancelar' }).query()).toBeNull();
	});

	it('a recusa aparece na página', async () => {
		await show(undefined, {
			form: { place: 'plano', notice: { kind: 'error', text: 'Tente de novo.' } }
		});
		await expect.element(page.getByRole('alert')).toHaveTextContent('Tente de novo.');
	});
});
