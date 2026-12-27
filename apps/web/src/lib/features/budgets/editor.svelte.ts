/**
 * Edição de um orçamento: o que está na tela, os totais, o salvamento e a cópia guardada na aba.
 * Só existe no navegador. Cada linha tem uma chave própria, porque a API identifica os itens pela
 * posição, e ela pode mudar enquanto uma resposta está a caminho.
 */
import { untrack } from 'svelte';
import { callApi, type ApiFailure } from '#lib/api/browser.js';
import { ALREADY_APPROVED } from '#lib/api/problem.js';
import type { components } from '#lib/api/schema.js';
import {
	checkBudget,
	itemErrors,
	MAX_ITEMS,
	previewBody,
	toBudgetBody,
	type BudgetData,
	type BudgetItemData
} from '#lib/schemas/budget.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { latest } from '#lib/utils/latest.js';
import { tabDraft } from '#lib/utils/tab-draft.js';
import { toastSuccess } from '#lib/utils/toast.js';
import { describeChanges, sameBudget, toBudgetForm, type BudgetDetails } from './budget.js';

type Totals = components['schemas']['Totals'];
type CatalogItem = Pick<
	components['schemas']['CatalogItem'],
	'id' | 'name' | 'description' | 'unit' | 'unit_price'
>;

const WAIT_MS = 300;

export type Row = BudgetItemData & { key: number };
type Heading = Omit<BudgetData, 'items'>;
export type EditorMessage =
	FormMessage | { kind: 'signed-out' } | { kind: 'approved'; text: string };

/** Recusa de um campo. Vale enquanto ele tiver o valor recusado. */
interface Refusal {
	key?: number;
	field: string;
	message: string;
	value: string;
}

interface Draft {
	/** A versão em que a edição se baseou. Uma mais nova quer dizer que outra pessoa salvou. */
	revision: number;
	customer: string;
	data: BudgetData;
	/** O último envio que ficou sem resposta: pode ter sido gravado. */
	unanswered?: BudgetData;
}

const ITEM_FIELDS = [
	'catalog_item_id',
	'name',
	'description',
	'unit',
	'quantity',
	'unit_price',
	'discount_kind',
	'discount_value'
] as const satisfies readonly (keyof BudgetItemData)[];
const HEADING_FIELDS = [
	'customer_id',
	'title',
	'notes',
	'valid_until',
	'discount_kind',
	'discount_value'
] as const satisfies readonly (keyof Heading)[];

const headingOf = (data: BudgetData): Heading => ({
	customer_id: data.customer_id,
	title: data.title,
	notes: data.notes,
	valid_until: data.valid_until,
	discount_kind: data.discount_kind,
	discount_value: data.discount_value
});

/** A cópia na aba pode ser de uma versão antiga do site, ou ter sido mexida. */
function isDraft(value: unknown): value is Draft {
	const draft = value as Partial<Draft> | undefined;
	const allText = (object: Record<string, unknown>, fields: readonly string[]) =>
		fields.every(
			(field) =>
				typeof object[field] === 'string' || (field === 'catalog_item_id' && object[field] === null)
		);
	const isData = (value: unknown) => {
		const data = value as Record<string, unknown> | undefined;
		return (
			!!data &&
			allText(data, HEADING_FIELDS) &&
			Array.isArray(data.items) &&
			data.items.every(
				(item: Record<string, unknown> | null) => !!item && allText(item, ITEM_FIELDS)
			)
		);
	};
	return (
		typeof draft?.revision === 'number' &&
		typeof draft.customer === 'string' &&
		isData(draft.data) &&
		(draft.unanswered === undefined || isData(draft.unanswered))
	);
}

/** A cópia, na aba, do que a pessoa digitou neste orçamento e não salvou. */
export const budgetDraft = (id: string, owner: string) => tabDraft<Draft>(`orcamento:${id}`, owner);

export function createEditor(
	saved: BudgetDetails,
	owner: string,
	{ slug, onsaved }: { slug: string; onsaved?: () => void }
) {
	const path = `/t/${slug}/budgets`;
	const draft = budgetDraft(saved.id, owner);

	/** O que está salvo, como nos campos. */
	let base = $state.raw(toBudgetForm(saved));
	let current = $state.raw(saved);
	/** Só avança quando esta tela salva ou descarta, para o aviso de conflito voltar ao recarregar. */
	let basis = saved.revision;
	let unanswered: BudgetData | undefined;
	let nextKey = 0;
	const toRow = (item: BudgetItemData): Row => ({ ...item, key: nextKey++ });

	const form = $state<Heading>(headingOf(base));
	let customer = $state(saved.customer.name);
	let rows = $state<Row[]>(base.items.map(toRow));

	let saving = $state(false);
	let recovered = $state(false);
	let message = $state.raw<EditorMessage>();
	let refusals = $state.raw<Refusal[]>([]);
	let previewRefusals = $state.raw<Refusal[]>([]);
	/** Para onde o foco vai. Sem `key`, é um campo fora dos itens. */
	let focus = $state.raw<{ key?: number; field: string }>();
	/** O que o leitor de tela ouve depois de mover. */
	let announcement = $state('');

	/** Sempre na mesma ordem de campos, para poder comparar como texto. */
	const typed = (): BudgetData => ({
		customer_id: form.customer_id,
		title: form.title,
		notes: form.notes,
		valid_until: form.valid_until,
		discount_kind: form.discount_kind,
		discount_value: form.discount_value,
		items: rows.map((item) => ({
			catalog_item_id: item.catalog_item_id,
			name: item.name,
			description: item.description,
			unit: item.unit,
			quantity: item.quantity,
			unit_price: item.unit_price,
			discount_kind: item.discount_kind,
			discount_value: item.discount_value
		}))
	});
	const text = $derived(JSON.stringify(typed()));
	const dirty = $derived(text !== JSON.stringify(base));
	const keysOf = () => rows.map(({ key }) => key);
	const rowOf = (key: number) => rows.find((row) => row.key === key);

	// ---- Totais: só os da API, presos às chaves das linhas ----

	/** Total de cada linha, pela chave dela. */
	let lines = $state.raw<Partial<Record<number, string>>>({});
	let sums = $state.raw<Omit<Totals, 'lines'>>(saved);
	/** Os números a que os totais na tela correspondem. */
	let priced = $state('');
	let previewFailed = $state<'unavailable' | 'signed-out'>();

	const numbersOf = (keys: number[], data: BudgetData) => {
		const preview = previewBody(data);
		return 'body' in preview ? JSON.stringify([keys, preview.body]) : '';
	};
	const pricing = $derived(previewBody(typed()));
	const numbers = $derived('body' in pricing ? JSON.stringify([keysOf(), pricing.body]) : '');
	const fresh = $derived(numbers !== '' && numbers === priced);
	const note = $derived.by(() => {
		if ('incomplete' in pricing) {
			return pricing.incomplete === 'discount'
				? 'Complete o desconto para atualizar o total.'
				: `Complete o item ${pricing.incomplete + 1} para atualizar o total.`;
		}
		if (fresh || !previewFailed) return error('total') ?? '';
		return previewFailed === 'signed-out'
			? 'Sua sessão terminou. Salve para entrar de novo: o que você digitou não se perde.'
			: 'Não foi possível atualizar o total agora. Dá para salvar mesmo assim.';
	});

	function price(asked: string, keys: number[], totals: Totals) {
		lines = Object.fromEntries(keys.map((key, position) => [key, totals.lines[position]]));
		sums = totals;
		priced = asked;
	}
	function priceAs(budget: BudgetDetails, keys: number[]) {
		const totals = { ...budget, lines: budget.items.map(({ total }) => total) };
		price(numbersOf(keys, toBudgetForm(budget)), keys, totals);
	}
	priceAs(saved, keysOf());

	const previews = latest(
		(asked: { numbers: string; keys: number[]; body: unknown }, signal: AbortSignal) =>
			callApi<Totals>(`${path}/preview`, { method: 'POST', body: asked.body, signal }),
		(result, asked) => {
			if (result.ok) price(asked.numbers, asked.keys, result.data);
			else if (Object.keys(result.fields).length) {
				previewRefusals = collect(result.fields, asked.keys).found;
			} else previewFailed = result.reason === 'signed-out' ? 'signed-out' : 'unavailable';
		},
		WAIT_MS
	);

	function askPreview() {
		previews.cancel();
		previewRefusals = [];
		previewFailed = undefined;
		if (fresh || !('body' in pricing)) return;
		previews.ask({ numbers, keys: keysOf(), body: pricing.body });
	}

	// ---- Erros ----

	function valueOf(field: string, key?: number): string {
		const source = key === undefined ? form : rowOf(key);
		if (!source) return '';
		if (field === 'discount') return `${source.discount_kind} ${source.discount_value}`;
		if (field in source) return String(source[field as 'discount_value']);
		return numbers;
	}

	/** De erros por posição para erros por linha. Uma linha que já foi removida não tem onde errar. */
	function collect(errors: Record<string, string>, keys: number[]) {
		const { top, rows: byRow } = itemErrors(errors);
		const found: Refusal[] = Object.entries(top).map(([field, message]) => ({
			field,
			message,
			value: valueOf(field)
		}));
		const detached: number[] = [];
		for (const [position, fields] of byRow) {
			const key = keys[position];
			const row = rowOf(key);
			if (!row) continue;
			for (const [field, message] of Object.entries(fields)) {
				if (field === 'catalog_item_id') {
					row.catalog_item_id = null;
					detached.push(key);
				} else found.push({ key, field, message, value: valueOf(field, key) });
			}
		}
		return { found, detached };
	}

	const positionOf = (key: number) => rows.findIndex((row) => row.key === key) + 1;

	function refuse(errors: Record<string, string>, keys: number[]) {
		const { found, detached } = collect(errors, keys);
		refusals = found;
		const first = found[0];
		if (first) {
			const where = first.key === undefined ? '' : `Confira o item ${positionOf(first.key)}: `;
			message = { kind: 'error', text: where + first.message };
			focus = { key: first.key, field: first.field || 'quantity' };
		} else if (detached.length) {
			const which = detached.map(positionOf);
			const several = which.length > 1;
			message = {
				kind: 'error',
				text: several
					? `Os itens ${new Intl.ListFormat('pt-BR').format(which.map(String))} saíram do catálogo e agora são avulsos. Nada mais mudou neles: salve de novo.`
					: `O item ${which[0]} saiu do catálogo e agora é avulso. Nada mais mudou nele: salve de novo.`
			};
		} else message = undefined;
	}

	function error(field: string, key?: number): string | undefined {
		return [...refusals, ...previewRefusals].find(
			(refusal) =>
				refusal.key === key && refusal.field === field && refusal.value === valueOf(field, key)
		)?.message;
	}

	// ---- Salvar ----

	/** O que está salvo passa a ser isto. Só muda na tela o que a pessoa não mexeu desde `sent`. */
	function accept(budget: BudgetDetails, keys: number[], sent: BudgetData) {
		current = budget;
		base = toBudgetForm(budget);
		basis = budget.revision;
		unanswered = undefined;
		for (const field of HEADING_FIELDS) {
			if (form[field] === sent[field]) Object.assign(form, { [field]: base[field] });
		}
		if (form.customer_id === budget.customer.id) customer = budget.customer.name;
		for (const [position, key] of keys.entries()) {
			const [row, before, after] = [rowOf(key), sent.items[position], base.items[position]];
			if (!row) continue;
			for (const field of ITEM_FIELDS) {
				if (row[field] === before[field]) Object.assign(row, { [field]: after[field] });
			}
		}
		// Se um número mudou durante o envio, a prévia dele já foi pedida e é a que vale.
		if (numbersOf(keys, base) === numbers) priceAs(budget, keys);
		refusals = [];
		message = undefined;
		recovered = false;
		void toastSuccess('Orçamento salvo');
		onsaved?.();
	}

	/** Devolve true se quem salvou foi esta tela, num envio que ficou sem resposta. */
	async function stale(keys: number[], sent: BudgetData, before: BudgetData | undefined) {
		const result = await callApi<BudgetDetails>(`${path}/${saved.id}`);
		if (!result.ok) {
			fail(result, keys);
			return false;
		}
		const theirs = toBudgetForm(result.data);
		if (sameBudget(sent, theirs)) {
			accept(result.data, keys, sent);
			return false;
		}
		current = result.data;
		base = theirs;
		if (before && sameBudget(before, theirs)) {
			basis = current.revision;
			return true;
		}
		message = { kind: 'stale', changes: describeChanges(result.data, typed()) };
		return false;
	}

	function fail(failure: ApiFailure, keys: number[]) {
		if (failure.reason === 'signed-out') message = { kind: 'signed-out' };
		else if (Object.keys(failure.fields).length) refuse(failure.fields, keys);
		else {
			const kind = failure.problem?.type === 'already-approved' ? 'approved' : 'error';
			message = { kind, text: failure.message };
		}
	}

	async function save(): Promise<void> {
		if (saving) return;
		if (await send()) await send();
	}

	/** Devolve true se é preciso enviar de novo, agora sobre a versão que esta tela já tinha gravado. */
	async function send(): Promise<boolean> {
		const keys = keysOf();
		const sent = typed();
		const { data, errors } = checkBudget(sent);
		if (!data) {
			refuse(errors, keys);
			return false;
		}
		saving = true;
		message = undefined;
		const before = unanswered;
		unanswered = sent;
		keep();
		const result = await callApi<BudgetDetails>(`${path}/${saved.id}`, {
			method: 'PUT',
			body: { revision: current.revision, budget: toBudgetBody(data) }
		});
		let again = false;
		if (result.ok && result.data.locked) {
			// Aprovado enquanto salvava: o que voltou é o que o cliente aprovou, e não esta edição.
			unanswered = before;
			message = { kind: 'approved', text: ALREADY_APPROVED };
			keep();
		} else if (result.ok) accept(result.data, keys, sent);
		else {
			// Recusado não foi gravado: volta a valer a dúvida que havia antes.
			if (result.reason !== 'unavailable') unanswered = before;
			if (result.problem?.type === 'stale') again = await stale(keys, sent, before);
			else fail(result, keys);
			keep();
		}
		saving = false;
		return again;
	}

	// ---- Cópia na aba ----

	let pending: ReturnType<typeof setTimeout> | undefined;
	/** O que estava na tela e o que estava salvo quando a cópia foi conferida pela última vez. */
	let kept: { text: string; saved: BudgetDetails };
	const upToDate = () => {
		// Lê os dois antes de comparar, para o efeito abaixo acompanhar os dois.
		const now = { text, saved: current };
		return now.text === kept.text && now.saved === kept.saved;
	};
	function keep() {
		clearTimeout(pending);
		pending = undefined;
		kept = { text, saved: current };
		if (dirty) draft.write({ revision: basis, customer, data: typed(), unanswered });
		else draft.clear();
	}
	/** Só grava o que falta: ao sair da conta, as cópias são apagadas e não podem voltar. */
	const flush = () => {
		if (!upToDate()) keep();
	};

	function show(data: BudgetData, customerName: string) {
		Object.assign(form, headingOf(data));
		customer = customerName;
		rows = data.items.map(toRow);
	}

	const found: unknown = draft.read();
	if (isDraft(found) && saved.customer_locked) {
		found.customer = saved.customer.name;
		found.data.customer_id = saved.customer.id;
	}
	if (isDraft(found) && !sameBudget(found.data, base)) {
		show(found.data, found.customer);
		recovered = true;
		unanswered = found.unanswered;
		if (found.revision < saved.revision && !(unanswered && sameBudget(unanswered, base))) {
			basis = found.revision;
			message = { kind: 'stale', changes: describeChanges(saved, typed()) };
		}
	} else draft.clear();
	kept = { text, saved: current };

	const stop = $effect.root(() => {
		$effect(() => {
			void numbers;
			untrack(askPreview);
		});
		$effect(() => {
			const done = upToDate();
			clearTimeout(pending);
			pending = done ? undefined : setTimeout(keep, WAIT_MS);
		});
	});
	const onhide = () => {
		if (document.visibilityState === 'hidden') flush();
	};
	document.addEventListener('visibilitychange', onhide);
	window.addEventListener('pagehide', flush);

	return {
		form,
		get customer() {
			return customer;
		},
		/** Depois do primeiro envio. Se a tela ainda tem outro cliente, é preciso poder desfazer. */
		get customerLocked() {
			return current.customer_locked && form.customer_id === current.customer.id;
		},
		chooseCustomer: (chosen: { id: string; name: string }) => {
			form.customer_id = chosen.id;
			customer = chosen.name;
		},
		get rows() {
			return rows;
		},
		get dirty() {
			return dirty;
		},
		get saving() {
			return saving;
		},
		get recovered() {
			return recovered;
		},
		get message() {
			return message;
		},
		get focus() {
			return focus;
		},
		get announcement() {
			return announcement;
		},
		get full() {
			return rows.length >= MAX_ITEMS;
		},
		get totals() {
			return { ...sums, fresh, note };
		},
		lineTotal: (key: number) => lines[key],
		error,
		add: (item?: CatalogItem) => {
			if (rows.length >= MAX_ITEMS) return;
			const row = toRow({
				catalog_item_id: item?.id ?? null,
				name: item?.name ?? '',
				description: item?.description ?? '',
				unit: item?.unit ?? 'un',
				quantity: '1',
				unit_price: item?.unit_price ?? '',
				discount_kind: 'percent',
				discount_value: ''
			});
			rows.push(row);
			focus = { key: row.key, field: item ? 'quantity' : 'name' };
		},
		move: (key: number, by: 1 | -1) => {
			const from = positionOf(key) - 1;
			const to = from + by;
			if (from < 0 || to < 0 || to >= rows.length) return;
			[rows[from], rows[to]] = [rows[to], rows[from]];
			// Na ponta, o botão usado fica desativado e não pode ter o foco.
			const atEnd = by < 0 ? to === 0 : to === rows.length - 1;
			focus = { key, field: by < 0 !== atEnd ? 'up' : 'down' };
			announcement = `${rows[to].name || 'Item'} agora é o ${to + 1} de ${rows.length}.`;
		},
		remove: (key: number) => {
			const position = positionOf(key) - 1;
			if (position < 0) return;
			rows.splice(position, 1);
			const next = rows[position];
			focus = next ? { key: next.key, field: 'name' } : { field: 'add' };
		},
		save,
		discard: () => {
			show(base, current.customer.name);
			priceAs(current, keysOf());
			refusals = [];
			message = undefined;
			recovered = false;
			basis = current.revision;
			unanswered = undefined;
			keep();
		},
		destroy: () => {
			flush();
			previews.cancel();
			stop();
			document.removeEventListener('visibilitychange', onhide);
			window.removeEventListener('pagehide', flush);
		}
	};
}

export type Editor = ReturnType<typeof createEditor>;
