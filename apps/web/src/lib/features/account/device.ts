const BROWSERS: [name: string, pattern: RegExp][] = [
	// A ordem importa: Edge e Opera também se dizem Chrome, e o Chrome também se diz Safari.
	['Edge', /\bEdg(?:e|A|iOS)?\//],
	['Opera', /\bOPR\//],
	['Samsung Internet', /\bSamsungBrowser\//],
	['Firefox', /\b(?:Firefox|FxiOS)\//],
	['Chrome', /\b(?:Chrome|CriOS)\//],
	['Safari', /\bVersion\/[\d.]+.*\bSafari\//]
];

const SYSTEMS: [label: string, pattern: RegExp][] = [
	['no iPhone', /\biPhone\b/],
	['no iPad', /\biPad\b/],
	['no Android', /\bAndroid\b/],
	['no Windows', /\bWindows\b/],
	['no Mac', /\bMacintosh\b/],
	['no Linux', /\bLinux\b|\bX11\b/]
];

const find = (table: [string, RegExp][], text: string) =>
	table.find(([, pattern]) => pattern.test(text))?.[0];

/** Nome legível de um dispositivo. É só uma pista: o navegador pode informar o que quiser. */
export function describeDevice(userAgent: string | null | undefined): string {
	const browser = find(BROWSERS, userAgent ?? '');
	const system = find(SYSTEMS, userAgent ?? '');
	if (!browser) return system ? `Navegador ${system}` : 'Navegador desconhecido';
	return system ? `${browser} ${system}` : browser;
}

const MINUTE = 60_000;
const UNITS: [unit: Intl.RelativeTimeFormatUnit, ms: number][] = [
	['day', 24 * 60 * MINUTE],
	['hour', 60 * MINUTE],
	['minute', MINUTE]
];
const relative = new Intl.RelativeTimeFormat('pt-BR', { numeric: 'auto' });

/** A API grava o último uso no máximo a cada 5 minutos: abaixo de 10, conta como agora. */
export function describeLastSeen(lastSeenAt: string, now: number): string {
	const elapsed = now - Date.parse(lastSeenAt);
	if (elapsed < 10 * MINUTE) return 'Em uso agora';
	const [unit, size] = UNITS.find(([, ms]) => elapsed >= ms) ?? UNITS[2];
	return `Último uso ${relative.format(-Math.floor(elapsed / size), unit)}`;
}
