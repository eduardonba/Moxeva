import type { ActionResult } from '$app/forms';
import type { Notice } from './api-form.js';
import { toastSuccess } from './toast.js';

/**
 * Depois de uma ação numa lista: confirma no canto da tela e, se o foco se perdeu com a linha que
 * saiu, leva-o para `fallback`. Uma recusa aparece na página, pelo `FormAlert`.
 */
export function announce(result: ActionResult, fallback?: HTMLElement | null): void {
	const notice =
		result.type === 'success' ? (result.data?.notice as Notice | undefined) : undefined;
	if (notice) void toastSuccess(notice.text);
	if (document.activeElement === document.body) fallback?.focus();
}
