import type { Cookies } from '@sveltejs/kit';
import { describe, expect, it, vi } from 'vitest';
import { readSessionToken, relaySessionCookie, SESSION_COOKIE } from './cookie.js';

const TOKEN = 'a1'.repeat(32);
const ATTRIBUTES = { path: '/', httpOnly: true, secure: true, sameSite: 'lax' };

function fakeCookies(value?: string) {
	return { get: vi.fn(() => value), set: vi.fn(), delete: vi.fn() };
}

function relay(...setCookies: string[]) {
	const cookies = fakeCookies();
	const headers = new Headers();
	for (const value of setCookies) headers.append('set-cookie', value);
	relaySessionCookie(cookies as unknown as Cookies, new Response(null, { headers }));
	return cookies;
}

describe('relaySessionCookie', () => {
	it('copia só a sessão, com os atributos daqui', () => {
		const cookies = relay(
			'outro=1; Path=/',
			`${SESSION_COOKIE}=${TOKEN}; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age=2592000`
		);
		expect(cookies.set.mock.calls).toEqual([
			[SESSION_COOKIE, TOKEN, { ...ATTRIBUTES, maxAge: 2_592_000 }]
		]);
	});

	it('não herda atributos inseguros da resposta', () => {
		const cookies = relay(`${SESSION_COOKIE}=${TOKEN}; Domain=evil.com; Max-Age=60`);
		expect(cookies.set).toHaveBeenCalledWith(SESSION_COOKIE, TOKEN, { ...ATTRIBUTES, maxAge: 60 });
	});

	it('apaga o cookie quando a API encerra a sessão', () => {
		const cookies = relay(`${SESSION_COOKIE}=; Path=/; HttpOnly; Secure; Max-Age=0`);
		expect(cookies.delete).toHaveBeenCalledWith(SESSION_COOKIE, ATTRIBUTES);
		expect(cookies.set).not.toHaveBeenCalled();
	});

	it('ignora valores fora do formato', () => {
		const cookies = relay(`${SESSION_COOKIE}=curto; Max-Age=60`, `x${SESSION_COOKIE}=; Max-Age=0`);
		expect(cookies.set).not.toHaveBeenCalled();
		expect(cookies.delete).not.toHaveBeenCalled();
	});
});

describe('readSessionToken', () => {
	it('só aceita o formato que a API gera', () => {
		expect(readSessionToken(fakeCookies(TOKEN) as unknown as Cookies)).toBe(TOKEN);
		for (const value of [undefined, '', 'curto', 'A1'.repeat(32), `${TOKEN}; x=1`]) {
			expect(readSessionToken(fakeCookies(value) as unknown as Cookies)).toBeUndefined();
		}
	});
});
