import type { ReactNode } from 'react';

export interface NavItem {
  key: string;
  label: string;
  href: string;
  icon?: ReactNode;
  group?: string;
  match?: 'exact' | 'prefix';
}

export function isSafeHref(href: string): boolean {
  return (
    href.startsWith('/') &&
    !href.startsWith('//') &&
    !/[\\\s]/.test(href) &&
    !Array.from(href).some(
      (char) =>
        char.charCodeAt(0) <= 32 ||
        (char.charCodeAt(0) >= 127 && char.charCodeAt(0) <= 159),
    )
  );
}

export function normalizePath(path: string): string {
  return path.split(/[?#]/, 1)[0].replace(/\/+$/, '') || '/';
}

export function getActiveItem(
  items: readonly NavItem[],
  pathname: string,
): NavItem | undefined {
  const path = normalizePath(pathname);
  let active: NavItem | undefined;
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
