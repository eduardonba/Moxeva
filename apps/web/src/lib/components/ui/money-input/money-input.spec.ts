import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import MoneyInput from './MoneyInput.svelte';

// Sem JavaScript, só existe o que veio do servidor.
describe('MoneyInput, como o servidor escreve', () => {
	it('o campo que a pessoa vê é o que vai no envio', () => {
		const { body } = render(MoneyInput, { props: { name: 'price', value: '1234.50' } });
		expect(body.match(/name="price"/g)).toHaveLength(1);
		expect(body).not.toContain('type="hidden"');
		expect(body).toContain('value="1.234,50"');
	});

	it('um texto que não é valor volta como foi digitado', () => {
		const { body } = render(MoneyInput, { props: { name: 'price', value: 'dez reais' } });
		expect(body).toContain('value="dez reais"');
	});
});
