/** Falha que não é da pessoa: API fora do ar, tempo esgotado ou erro interno. */
export const UNAVAILABLE_MESSAGE =
	'Não foi possível concluir agora. Tente de novo em alguns instantes.';

/** A função da pessoa na empresa não inclui a ação. */
export const FORBIDDEN_MESSAGE = 'Sua função nesta empresa não permite fazer isso.';

/** Mudar algo numa empresa que a equipe do Moxeva suspendeu. */
export const SUSPENDED_MESSAGE =
	'A empresa está suspensa. Dá para ler e baixar, mas não para mudar.';

/** Cliente ou item do catálogo que não pode ser excluído. */
export const IN_USE_MESSAGE = 'Já está em um orçamento, então só pode ser arquivado.';

/** O que a pessoa tentou mudar sumiu, ou ela saiu da empresa. A API não diz qual dos dois. */
export const NOT_FOUND_MESSAGE = 'Isto não existe mais ou você não tem mais acesso.';
