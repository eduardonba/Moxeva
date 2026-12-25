// Testes de componente rodam com o CSS real do app (Tailwind + tokens), para que
// largura de tela, truncamento e visibilidade sejam verificados como na tela.
import '../routes/layout.css';
import { beforeAll } from 'vitest';
import { userEvent } from 'vitest/browser';

// Num disco lento, o primeiro clique de um navegador recém-aberto levou até 35 s, e o primeiro
// teste da rodada estourava o tempo, qualquer que fosse. Este clique paga essa espera.
beforeAll(async () => {
	const button = document.createElement('button');
	button.textContent = 'Aquecer';
	document.body.append(button);
	await userEvent.click(button, { timeout: 120_000 });
	button.remove();
}, 130_000);
