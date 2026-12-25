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
	| { kind: 'invalid-link' }
	/** Outro cadastro já usa o valor. Sem `existing`, ele acabou de ser excluído. */
	| { kind: 'duplicate'; existing: { id: string; archived: boolean } | null }
	/** Alguém salvou antes: o que está salvo de diferente, como aparece na tela. */
	| { kind: 'stale'; changes: DescribedField[] };

export type DescribedField = { label: string; value: string };

/**
 * Formulário ligado a uma form action. Sem JavaScript ele é enviado do mesmo jeito; com
 * JavaScript, mostra os erros antes de enviar e mantém na tela o que foi digitado.
 * Uso: `<form method="POST" {@attach enhance}>`.
 */
export function apiForm<T extends Record<string, unknown>>(
	validated: SuperValidated<T, FormMessage>,
	schema: ZodValidationSchema,
	{
		keepOnReload = false,
		linked = {},
		onsaved
	}: {
		/** Mantém o que foi digitado quando os dados da página são carregados de novo. */
		keepOnReload?: boolean;
		/** Campos cuja regra depende de outro. Quando ele muda, o erro deles é conferido de novo. */
		linked?: Record<string, FormPathLeaves<T>[]>;
		/** Deu certo. A página já foi carregada de novo. */
		onsaved?: () => void;
	} = {}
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
			// Nenhum formulário tem campos aninhados: todo caminho é um campo.
			for (const path of paths.flatMap((path) => [path, ...(linked[path] ?? [])])) {
				if (errors[path]) void form.validate(path as FormPathLeaves<T>);
			}
		},
		// O servidor nunca devolve a senha; sem isto o campo ficaria vazio a cada erro. Já a revisão
		// é a dele: depois de avisar que alguém salvou antes, salvar de novo precisa valer.
		onUpdate({ form: updated }) {
			if (updated.valid) return;
			const { revision } = updated.data;
			updated.data = { ...get(form.form), ...(revision === undefined ? {} : { revision }) };
		},
		onUpdated({ form: updated }) {
			if (!sent || updated.message?.kind !== 'success') return;
			void toastSuccess(updated.message.text);
			onsaved?.();
		},
		onError() {
			form.message.set({ kind: 'error', text: UNAVAILABLE_MESSAGE });
		}
	});
	return { ...form, enhance: fromAction((element: HTMLFormElement) => form.enhance(element)) };
}
