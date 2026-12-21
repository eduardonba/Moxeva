import type { Component } from 'svelte';

/** Props que o Icon repassa a um ícone do phosphor-svelte. */
export type IconProps = {
	size?: number;
	weight?: 'regular' | 'fill';
	class?: string;
	'aria-hidden'?: 'true';
	role?: 'img';
	'aria-label'?: string;
};

/** Um ícone do phosphor-svelte (import profundo: phosphor-svelte/lib/Nome). */
export type IconComponent = Component<IconProps>;
