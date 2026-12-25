/** Rola até um aviso recém-mostrado: quem enviou pode estar longe dele e achar que deu certo. */
export const reveal = (alert: HTMLElement): void => alert.scrollIntoView({ block: 'nearest' });
