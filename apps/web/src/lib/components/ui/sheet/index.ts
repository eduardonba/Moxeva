import { Dialog as DialogPrimitive } from 'bits-ui';

export { default as Description } from '#lib/components/ui/dialog/dialog-description.svelte';
export { default as Title } from '#lib/components/ui/dialog/dialog-title.svelte';
export { default as Content } from './sheet-content.svelte';

export const Root = DialogPrimitive.Root;
export const Trigger = DialogPrimitive.Trigger;
export const Close = DialogPrimitive.Close;
