const UUID = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/;

/** Identificador no formato da API. Ele vira parte do caminho da chamada: o resto é recusado. */
export const isUuid = (value: string): boolean => UUID.test(value);
