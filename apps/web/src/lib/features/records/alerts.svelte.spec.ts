import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import RecordAlert from './RecordAlert.svelte';

const ID = '01a29fd5-236a-75ed-9575-d0b687496ed2';
const href = (id: string) => `/t/lume/clientes/${id}`;

describe('RecordAlert', () => {
	it('edição simultânea: lista o que está salvo e diz o que acontece ao salvar de novo', async () => {
		await render(RecordAlert, {
			href,
			message: {
				kind: 'stale',
				changes: [
					{ label: 'Telefone', value: '(11) 3333-4444' },
					{ label: 'Observações', value: '' }
				]
			}
		});
		const alert = page.getByRole('alert');
		await expect.element(alert).toMatchTextContent(/Alguém salvou este cadastro/);
		await expect.element(alert).toMatchTextContent(/Telefone \(11\) 3333-4444/);
		await expect.element(alert).toMatchTextContent(/Observações vazio/);
		await expect.element(alert).toMatchTextContent(/Se salvar de novo/);
	});

	it('edição simultânea que deu no mesmo não mostra uma lista vazia', async () => {
		const { container } = await render(RecordAlert, {
			href,
			message: { kind: 'stale', changes: [] }
		});
		await expect.element(page.getByRole('alert')).toBeVisible();
		expect(container.querySelector('dl')).toBeNull();
	});

	it('repetido: leva ao cadastro que já existe', async () => {
		await render(RecordAlert, {
			href,
			message: { kind: 'duplicate', existing: { id: ID, archived: false } }
		});
		const link = page.getByRole('link', { name: 'Abrir o cadastro que já existe' });
		await expect.element(link).toHaveAttribute('href', `/t/lume/clientes/${ID}`);
		await expect.element(page.getByRole('alert')).not.toMatchTextContent(/arquivado/);
	});

	it('repetido de um arquivado: diz que dá para desarquivar', async () => {
		await render(RecordAlert, {
			href,
			message: { kind: 'duplicate', existing: { id: ID, archived: true } }
		});
		await expect.element(page.getByRole('alert')).toMatchTextContent(/está arquivado/);
	});

	it('repetido de um que acabou de ser excluído: sem link', async () => {
		await render(RecordAlert, { href, message: { kind: 'duplicate', existing: null } });
		await expect.element(page.getByRole('alert')).toMatchTextContent(/Tente salvar de novo/);
		expect(page.getByRole('link').query()).toBeNull();
	});

	it('um valor de 120 letras sem espaço cabe em 375 px', async () => {
		await page.viewport(375, 800);
		const { container } = await render(RecordAlert, {
			href,
			message: { kind: 'stale', changes: [{ label: 'Nome', value: 'W'.repeat(120) }] }
		});
		await expect.element(page.getByRole('alert')).toBeVisible();
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});
