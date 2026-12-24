import {
	clientIp,
	expect,
	NEW_PASSWORD,
	newEmail,
	PASSWORD,
	readLink,
	signIn,
	signOut,
	signUp,
	test
} from './helpers.js';

test('ciclo completo: cadastro, saída, entrada, recuperação e senha nova', async ({ page }) => {
	test.slow(); // O percurso mais longo: passa por todas as telas de conta.
	const email = await signUp(page);
	await page.goto('/conta');
	await expect(page.getByLabel('Nome')).toHaveValue('Ana Lima');
	await expect(page.getByLabel('E-mail')).toHaveValue(email);

	await signOut(page);
	await page.getByRole('link', { name: 'Entrar' }).click();
	await signIn(page, email, PASSWORD);
	await expect(page).toHaveURL('/empresas/nova');
	await signOut(page);

	await page.goto('/recuperar-senha');
	await page.getByLabel('E-mail').fill(email);
	await page.getByRole('button', { name: 'Enviar link' }).click();
	await expect(page.getByText('Se houver uma conta com este e-mail')).toBeVisible();
	const link = await readLink(email, '/recuperar-senha/nova');
	await page.goto(link);
	await page.getByLabel('Nova senha').fill(NEW_PASSWORD);
	await page.getByRole('button', { name: 'Salvar nova senha' }).click();
	await expect(page.getByText('Senha alterada. Entre com a nova senha.')).toBeVisible();

	await signIn(page, email, PASSWORD);
	await expect(page.getByRole('alert')).toHaveText('E-mail ou senha incorretos.');
	await signIn(page, email, NEW_PASSWORD);
	await expect(page).toHaveURL('/empresas/nova');

	await page.goto(link);
	await expect(page.getByRole('heading', { name: 'Este link não funciona mais' })).toBeVisible();
});

test('senha recusada mantém o que foi digitado e não gasta o link', async ({ page }) => {
	const email = newEmail();
	await page.goto('/cadastro');
	await page.getByLabel('E-mail').fill(email);
	await page.getByRole('button', { name: 'Continuar' }).click();
	await page.goto(await readLink(email, '/cadastro/confirmar'));
	await page.getByLabel('Seu nome').fill('Ana Lima');
	const password = page.getByLabel('Senha', { exact: true });
	await password.fill('1q2w3e4r5t6y');
	await page.getByRole('button', { name: 'Criar conta' }).click();
	await expect(password).toHaveAttribute('aria-invalid', 'true');
	await expect(password).toHaveValue('1q2w3e4r5t6y');
	await expect(page.getByLabel('Seu nome')).toHaveValue('Ana Lima');
	await password.fill(PASSWORD);
	await page.getByRole('button', { name: 'Criar conta' }).click();
	await expect(page).toHaveURL('/empresas/nova');
});

test('nome atualizado aparece no menu', async ({ page }) => {
	await signUp(page);
	await page.goto('/conta');
	await page.getByLabel('Nome').fill('Ana Souza');
	await page.getByRole('button', { name: 'Salvar' }).click();
	await expect(page.getByText('Nome atualizado')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Menu da conta de Ana Souza' })).toBeVisible();
});

test('desconectar outro dispositivo o leva para a entrada', async ({ page, browser }) => {
	const email = await signUp(page);
	const other = await browser.newContext({ extraHTTPHeaders: { 'x-e2e-client-ip': clientIp() } });
	const otherPage = await other.newPage();
	await otherPage.goto('/entrar?voltar=%2Fconta');
	await signIn(otherPage, email, PASSWORD);
	await expect(otherPage).toHaveURL('/conta');

	await page.goto('/conta/seguranca');
	await expect(page.getByText('Este dispositivo', { exact: true })).toHaveCount(1);
	await page.getByRole('button', { name: /^Desconectar Chrome/ }).click();
	await expect(page.getByText('Dispositivo desconectado')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Desconectar os outros' })).toHaveCount(0);

	await otherPage.getByRole('link', { name: 'Segurança' }).click();
	await expect(otherPage).toHaveURL('/entrar?voltar=%2Fconta%2Fseguranca');
	await other.close();
});

test('desconectar os outros pede confirmação', async ({ page, browser }) => {
	const email = await signUp(page);
	const other = await browser.newContext({ extraHTTPHeaders: { 'x-e2e-client-ip': clientIp() } });
	const otherPage = await other.newPage();
	await otherPage.goto('/entrar?voltar=%2Fconta');
	await signIn(otherPage, email, PASSWORD);
	await expect(otherPage).toHaveURL('/conta');

	await page.goto('/conta/seguranca');
	const open = page.getByRole('button', { name: 'Desconectar os outros' });
	await open.click();
	await page.getByRole('button', { name: 'Cancelar' }).click();
	await expect(page.getByRole('dialog')).toHaveCount(0);
	await otherPage.reload();
	await expect(otherPage).toHaveURL('/conta');

	await open.click();
	await page.getByRole('dialog').getByRole('button', { name: 'Desconectar' }).click();
	await expect(page.getByText('Outros dispositivos desconectados')).toBeVisible();
	await otherPage.reload();
	await expect(otherPage).toHaveURL('/entrar?voltar=%2Fconta');
	await other.close();
});

test('confirmações aparecem mesmo se o JavaScript não carregar', async ({ page, browser }) => {
	const email = await signUp(page);
	const other = await browser.newContext({ extraHTTPHeaders: { 'x-e2e-client-ip': clientIp() } });
	const otherPage = await other.newPage();
	await otherPage.goto('/entrar?voltar=%2Fconta');
	await signIn(otherPage, email, PASSWORD);
	await expect(otherPage).toHaveURL('/conta');
	await other.close();

	// Ligado, mas sem chegar: o mesmo que clicar antes da hora numa conexão lenta.
	await page.route('**/_app/**/*.js', (route) => route.abort());
	await page.goto('/conta');
	await page.getByLabel('Nome').fill('Ana Souza');
	await page.getByRole('button', { name: 'Salvar' }).click();
	await expect(page.getByText('Nome atualizado')).toBeVisible();

	await page.goto('/conta/seguranca');
	await page.getByRole('button', { name: /^Desconectar Chrome/ }).click();
	await expect(page.getByText('Dispositivo desconectado')).toBeVisible();
	await expect(page.getByRole('button', { name: /^Desconectar Chrome/ })).toHaveCount(0);
});

test('trocar a senha mantém este dispositivo e desconecta os outros', async ({ page, browser }) => {
	const email = await signUp(page);
	const other = await browser.newContext({ extraHTTPHeaders: { 'x-e2e-client-ip': clientIp() } });
	const otherPage = await other.newPage();
	await otherPage.goto('/entrar?voltar=%2Fconta');
	await signIn(otherPage, email, PASSWORD);
	await expect(otherPage).toHaveURL('/conta');

	await page.goto('/conta/seguranca');
	const current = page.getByLabel('Senha atual');
	await current.fill('senha errada mesmo');
	await page.getByLabel('Senha nova').fill(NEW_PASSWORD);
	await page.getByRole('button', { name: 'Trocar senha' }).click();
	await expect(current).toHaveAttribute('aria-invalid', 'true');
	await current.fill(PASSWORD);
	await page.getByRole('button', { name: 'Trocar senha' }).click();
	await expect(page.getByText('Senha alterada')).toBeVisible();
	await expect(current).toHaveValue('');

	await page.reload();
	await expect(page).toHaveURL('/conta/seguranca');
	await otherPage.reload();
	await expect(otherPage).toHaveURL('/entrar?voltar=%2Fconta');
	await other.close();
});

test('sessão encerrada com o formulário aberto leva para a entrada e volta', async ({ page }) => {
	const email = await signUp(page);
	await page.goto('/conta/seguranca');
	await page.context().clearCookies({ name: '__Host-sid' });
	await page.getByLabel('Senha atual').fill(PASSWORD);
	await page.getByLabel('Senha nova').fill(NEW_PASSWORD);
	await page.getByRole('button', { name: 'Trocar senha' }).click();
	await expect(page).toHaveURL('/entrar?voltar=%2Fconta%2Fseguranca');
	await signIn(page, email, PASSWORD);
	await expect(page).toHaveURL('/conta/seguranca');
});

test('endereço externo em voltar é ignorado', async ({ page }) => {
	const email = await signUp(page);
	await signOut(page);
	for (const target of ['//evil.example', 'https://evil.example', '/\\evil.example']) {
		await page.goto(`/entrar?voltar=${encodeURIComponent(target)}`);
		await signIn(page, email, PASSWORD);
		await expect(page).toHaveURL('/empresas/nova');
		await signOut(page);
	}
});

test('muitas senhas erradas mostram quanto esperar', async ({ page }) => {
	const email = await signUp(page);
	await signOut(page);
	await page.goto('/entrar');
	for (let attempt = 0; attempt < 10; attempt++) {
		await Promise.all([
			page.waitForResponse((response) => response.request().method() === 'POST'),
			signIn(page, email, 'senha errada mesmo')
		]);
		await expect(page.getByRole('alert')).toHaveText('E-mail ou senha incorretos.');
	}
	await signIn(page, email, PASSWORD);
	await expect(page.getByRole('alert')).toHaveText(/Tente de novo em \d+ minutos\./);
});

test('cookie de sessão tem os atributos de segurança e não é visto por scripts', async ({
	page
}) => {
	await signUp(page);
	const cookie = (await page.context().cookies()).find(({ name }) => name === '__Host-sid');
	expect(cookie).toMatchObject({
		domain: 'localhost',
		httpOnly: true,
		path: '/',
		sameSite: 'Lax',
		secure: true
	});
	expect(await page.evaluate(() => document.cookie)).not.toContain('__Host-sid');
});

test('abrir /sair por um link não desconecta', async ({ page }) => {
	await signUp(page);
	await page.goto('/sair');
	await expect(page).toHaveURL('/');
	await expect(page.getByRole('link', { name: 'Criar minha empresa' })).toBeVisible();
});

test.describe('sem JavaScript', () => {
	test.use({ javaScriptEnabled: false });

	test('cadastro, erro, troca de nome e saída funcionam', async ({ page }) => {
		const email = newEmail();
		await page.goto('/cadastro');
		await page.getByRole('button', { name: 'Continuar' }).click();
		await expect(page.getByLabel('E-mail')).toHaveAttribute('aria-invalid', 'true');
		await page.getByLabel('E-mail').fill(email);
		await page.getByRole('button', { name: 'Continuar' }).click();
		await expect(page.getByRole('heading', { name: 'Confira seu e-mail' })).toBeVisible();

		await page.goto(await readLink(email, '/cadastro/confirmar'));
		await page.getByLabel('Seu nome').fill('Ana Lima');
		await page.getByLabel('Senha', { exact: true }).fill('1q2w3e4r5t6y');
		await page.getByRole('button', { name: 'Criar conta' }).click();
		await expect(page.getByLabel('Seu nome')).toHaveValue('Ana Lima');
		// A senha recusada não volta no HTML.
		expect(await page.content()).not.toContain('1q2w3e4r5t6y');
		await page.getByLabel('Senha', { exact: true }).fill(PASSWORD);
		await page.getByRole('button', { name: 'Criar conta' }).click();
		await expect(page).toHaveURL('/empresas/nova');

		await page.goto('/conta');
		await page.getByLabel('Nome').fill('Ana Souza');
		await page.getByRole('button', { name: 'Salvar' }).click();
		await expect(page.getByRole('status')).toHaveText('Nome atualizado');
		await page.getByRole('button', { name: 'Sair' }).click();
		await expect(page).toHaveURL('/');

		await page.goto('/entrar');
		await signIn(page, email, PASSWORD);
		await expect(page).toHaveURL('/empresas/nova');
	});
});
