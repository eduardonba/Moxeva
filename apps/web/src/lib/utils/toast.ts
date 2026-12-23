/** Confirmação rápida no canto da tela. A biblioteca só é baixada depois que a página abre. */
export async function toastSuccess(text: string): Promise<void> {
	const { toast } = await import('svelte-sonner');
	toast.success(text);
}
