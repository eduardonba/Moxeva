import { fromAction } from 'svelte/attachments';
import { get } from 'svelte/store';
import { superForm, type FormPathLeaves, type SuperValidated } from 'sveltekit-superforms';
import { zodClient, type ZodValidationSchema } from 'sveltekit-superforms/adapters/zod4';
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';
import { toastSuccess } from './toast.js';

/** Resposta que é só um texto: o que deu certo ou o motivo da recusa. */
export type Notice = { kind: 'error'; text: string } | { kind: 'success'; text: string };

/** O que uma action devolve além dos erros de cada campo. */
export type FormMessage =
	| Notice
	/** O pedido foi aceito e um link vai para este endereço, se for o caso. */
	| { kind: 'link-sent'; email: string }
	| { kind: 'invalid-link' };

/**
 * Formulário ligado a uma form action. Sem JavaScript ele é enviado do mesmo jeito; com
 * JavaScript, mostra os erros antes de enviar e mantém na tela o que foi digitado.
 * Uso: `<form method="POST" {@attach enhance}>`.
 */
export function apiForm<T extends Record<string, unknown>>(
	validated: SuperValidated<T, FormMessage>,
	schema: ZodValidationSchema,
	/** Mantém o que foi digitado quando os dados da página são carregados de novo. */
	{ keepOnReload = false } = {}
) {
	// Enviado antes de o JavaScript carregar, a confirmação já veio escrita na página.
	let sent = false;
	const form = superForm<T, FormMessage>(validated, {
		validators: zodClient(schema as never) as never,
		resetForm: false,
		applyAction: keepOnReload ? 'never' : true,
		taintedMessage: null,
		// Com `novalidate` no formulário, que evita os balões do navegador, o Superforms também
		// deixa de validar no envio. Por isso a validação é pedida aqui.
		async onSubmit({ cancel }) {
			form.message.set(undefined);
			const { valid } = await form.validateForm({ update: true });
			if (!valid) return cancel();
			sent = true;
		},
		// Validar ao sair do campo faria o texto do erro empurrar o botão no meio do clique, e o
		// clique se perderia. O erro surge no envio e some assim que a pessoa corrige.
		validationMethod: 'onsubmit',
		onChange({ paths }) {
			const errors = get(form.errors) as Record<string, unknown>;
			for (const path of paths) {
				// Os formulários de conta não têm campos aninhados: todo caminho é um campo.
				if (errors[path]) void form.validate(path as FormPathLeaves<T>);
			}
		},
		// O servidor nunca devolve a senha; sem isto o campo ficaria vazio a cada erro.
		onUpdate({ form: updated }) {
			if (!updated.valid) updated.data = get(form.form);
		},
		onUpdated({ form: updated }) {
			if (sent && updated.message?.kind === 'success') void toastSuccess(updated.message.text);
		},
		onError() {
			form.message.set({ kind: 'error', text: UNAVAILABLE_MESSAGE });
		}
	});
	return { ...form, enhance: fromAction((element: HTMLFormElement) => form.enhance(element)) };
}
