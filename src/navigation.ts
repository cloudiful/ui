export interface StockNavigationItem {
  key: string;
  label: string;
  href: string;
  icon: string;
  group?: string;
  match: 'exact' | 'prefix';
  application: string;
}

export function isSafeHref(href: string): boolean {
  return (
    href.startsWith('/') &&
    !href.startsWith('//') &&
    !/[\\]/.test(href) &&
    !Array.from(href).some(
      (char) => char.charCodeAt(0) <= 32 || char.charCodeAt(0) === 127,
    )
  );
}

export function normalizePath(path: string): string {
  return path.split(/[?#]/, 1)[0].replace(/\/+$/, '') || '/';
}

export function getActiveItem(
  items: readonly StockNavigationItem[],
  pathname: string,
): StockNavigationItem | undefined {
  const path = normalizePath(pathname);
  let active: StockNavigationItem | undefined;
  let length = -1;
  for (const item of items) {
    if (!isSafeHref(item.href)) continue;
    const target = normalizePath(item.href);
    const matches =
      path === target ||
      (item.match === 'prefix' &&
        (target === '/' || path.startsWith(`${target}/`)));
    if (matches && target.length > length) {
      active = item;
      length = target.length;
    }
  }
  return active;
}
