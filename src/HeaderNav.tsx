import { Fragment, type ReactNode } from 'react';
import type { LinkProps } from './AppShell';
import { isSafeHref, type NavItem } from './navigation';

export type HeaderNavItem = Pick<NavItem, 'key' | 'label' | 'href'>;

export interface HeaderNavProps {
  items: readonly HeaderNavItem[];
  activeKey?: string | null;
  label: string;
  renderLink?: (
    item: HeaderNavItem,
    children: ReactNode,
    props: LinkProps,
  ) => ReactNode;
  className?: string;
}

export function HeaderNav({
  items,
  activeKey,
  label,
  renderLink,
  className = '',
}: HeaderNavProps) {
  return (
    <nav aria-label={label} className={`cfui-header-nav ${className}`}>
      {items
        .filter((item) => isSafeHref(item.href))
        .map((item) => {
          const props: LinkProps = {
            href: item.href,
            className: 'cfui-header-link',
            'aria-current': item.key === activeKey ? 'page' : undefined,
          };
          return (
            <Fragment key={item.key}>
              {renderLink ? (
                renderLink(item, item.label, props)
              ) : (
                <a {...props}>{item.label}</a>
              )}
            </Fragment>
          );
        })}
    </nav>
  );
}
