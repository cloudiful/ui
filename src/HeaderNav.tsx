import { Fragment, type ReactNode } from 'react';
import type { LinkProps } from './AppShell';
import { isSafeHref, type NavItem } from './navigation';

type HeaderNavLinkItem = Pick<NavItem, 'key' | 'label' | 'href' | 'icon'> & {
  onSelect?: never;
};

export type HeaderNavItem =
  | HeaderNavLinkItem
  | (Pick<NavItem, 'key' | 'label' | 'icon'> & {
      href?: never;
      onSelect: () => void;
    });

export interface HeaderNavProps {
  items: readonly HeaderNavItem[];
  activeKey?: string | null;
  label: string;
  renderLink?: (
    item: HeaderNavLinkItem,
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
    <nav
      aria-label={label}
      className={`cfui-header-nav ${className}`}
      onFocusCapture={(event) => {
        if (!(event.target instanceof Element)) return;
        const link = event.target.closest('.cfui-header-link');
        if (link?.closest('.cfui-header-nav') === event.currentTarget) {
          link.scrollIntoView({
            block: 'nearest',
            inline: 'nearest',
            behavior: 'instant',
          });
        }
      }}
    >
      {items.map((item) => {
        const children = (
          <>
            {item.icon != null && (
              <span className="cfui-header-icon" aria-hidden="true">
                {item.icon}
              </span>
            )}
            {item.label}
          </>
        );
        const commonProps = {
          className: 'cfui-header-link',
          'aria-current':
            item.key === activeKey ? ('page' as const) : undefined,
        };
        if (item.href !== undefined) {
          if (!isSafeHref(item.href)) return null;
          const props: LinkProps = { ...commonProps, href: item.href };
          return (
            <Fragment key={item.key}>
              {renderLink ? (
                renderLink(item, children, props)
              ) : (
                <a {...props}>{children}</a>
              )}
            </Fragment>
          );
        }
        return (
          <button
            key={item.key}
            type="button"
            {...commonProps}
            onClick={item.onSelect}
          >
            {children}
          </button>
        );
      })}
    </nav>
  );
}
