import { type ReactNode } from 'react';
import { ChevronRight } from 'lucide-react';
import type { LinkProps } from './AppShell';
import { isSafeHref } from './navigation';

export interface HeaderPathLinkItem {
  key: string;
  label: ReactNode;
  href: string;
  onSelect?: never;
}

export interface HeaderPathActionItem {
  key: string;
  label: ReactNode;
  href?: never;
  onSelect: () => void;
}

export interface HeaderPathTextItem {
  key: string;
  label: ReactNode;
  href?: never;
  onSelect?: never;
}

export type HeaderPathItem =
  HeaderPathLinkItem | HeaderPathActionItem | HeaderPathTextItem;

export interface HeaderPathProps {
  items: readonly HeaderPathItem[];
  label: string;
  renderLink?: (
    item: HeaderPathLinkItem,
    children: ReactNode,
    props: LinkProps,
  ) => ReactNode;
  className?: string;
}

export function HeaderPath({
  items,
  label,
  renderLink,
  className = '',
}: HeaderPathProps) {
  if (items.length === 0) return null;

  return (
    <nav
      aria-label={label}
      className={`cfui-header-path ${className}`}
      onFocusCapture={(event) => {
        if (!(event.target instanceof Element)) return;
        const target = event.target.closest('.cfui-header-path-link');
        if (target?.closest('.cfui-header-path') === event.currentTarget) {
          target.scrollIntoView({
            block: 'nearest',
            inline: 'nearest',
            behavior: 'instant',
          });
        }
      }}
    >
      <ol className="cfui-header-path-list">
        {items.map((item, index) => {
          const last = index === items.length - 1;
          let content: ReactNode;
          if (last) {
            content = (
              <span className="cfui-header-path-current" aria-current="page">
                {item.label}
              </span>
            );
          } else if (item.href !== undefined) {
            if (!isSafeHref(item.href)) {
              content = (
                <span className="cfui-header-path-text">{item.label}</span>
              );
            } else {
              const props: LinkProps = {
                href: item.href,
                className: 'cfui-header-path-link',
              };
              content = renderLink ? (
                renderLink(item, item.label, props)
              ) : (
                <a {...props}>{item.label}</a>
              );
            }
          } else if (item.onSelect != null) {
            content = (
              <button
                type="button"
                className="cfui-header-path-link"
                onClick={item.onSelect}
              >
                {item.label}
              </button>
            );
          } else {
            content = (
              <span className="cfui-header-path-text">{item.label}</span>
            );
          }
          return (
            <li key={item.key} className="cfui-header-path-item">
              {index > 0 && (
                <ChevronRight
                  className="cfui-header-path-separator"
                  size={14}
                  aria-hidden="true"
                />
              )}
              {content}
            </li>
          );
        })}
      </ol>
    </nav>
  );
}
