const DAY = 24 * 60 * 60 * 1000;
const calendar = new Intl.DateTimeFormat('en-CA', { timeZone: 'America/Sao_Paulo' });

/** Dia do calendário no Brasil, em número de dias, para poder subtrair um do outro. */
const dayOf = (instant: number) => Date.parse(calendar.format(instant)) / DAY;

/** Quanto falta para um convite vencer, contado em dias do calendário, e não em horas. */
export function describeExpiry(expiresAt: string, now: number): string {
	const end = Date.parse(expiresAt);
	if (end <= now) return 'Vencido';
	const days = dayOf(end) - dayOf(now);
	if (days === 0) return 'Vence hoje';
	return `Vence em ${days} ${days === 1 ? 'dia' : 'dias'}`;
}
