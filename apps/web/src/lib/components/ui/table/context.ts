import { createContext } from 'svelte';

/** Id da legenda: dá nome à tabela quando a área dela rola. */
export const [getCaptionId, setCaptionId] = createContext<string>();
