import {
  useId,
  useState,
  type ReactNode,
  type AnchorHTMLAttributes,
} from 'react';
import { Dialog } from 'radix-ui';
import { Menu, PanelLeftClose, PanelLeftOpen, X } from 'lucide-react';
import {
  getActiveItem,
  isSafeHref,
  type StockNavigationItem,
} from './navigation';
import { NavigationIcon } from './icons';

export type StockLinkProps = AnchorHTMLAttributes<HTMLAnchorElement> & {
  href: string;
};
export interface StockShellProps {
  items: readonly StockNavigationItem[];
  pathname: string;
  children: ReactNode;
  brand?: ReactNode;
  brandHref?: string;
  header?: ReactNode;
  footer?: ReactNode;
  locale?: string;
  theme?: 'light' | 'dark' | 'system';
  loading?: boolean;
  error?: ReactNode;
  className?: string;
  contentClassName?: string;
  renderLink?: (
    item: StockNavigationItem,
    children: ReactNode,
    anchorProps: StockLinkProps,
  ) => ReactNode;
}

export function StockShell({
  items,
  pathname,
  children,
  brand = '韭命',
  brandHref = '/watchlist',
  header,
  footer,
  locale = 'zh',
  theme = 'system',
  loading = false,
  error,
  className = '',
  contentClassName = '',
  renderLink,
}: StockShellProps) {
  const [collapsed, setCollapsed] = useState(() => {
    try {
      return (
        typeof window !== 'undefined' &&
        window.localStorage.getItem('stock.shell.collapsed') === 'true'
      );
    } catch {
      return false;
    }
  });
  const [open, setOpen] = useState(false);
  const id = useId();
  const zh = locale.startsWith('zh');
  const text = zh
    ? {
        nav: '主导航',
        open: '打开导航',
        close: '关闭导航',
        expand: '展开侧栏',
        collapse: '收起侧栏',
        skip: '跳至主要内容',
        loading: '加载中',
      }
    : {
        nav: 'Main navigation',
        open: 'Open navigation',
        close: 'Close navigation',
        expand: 'Expand sidebar',
        collapse: 'Collapse sidebar',
        skip: 'Skip to main content',
        loading: 'Loading',
      };
  const active = getActiveItem(items, pathname);
  const safeItems = items.filter((item) => isSafeHref(item.href));
  const navigation = (mobile: boolean) => (
    <nav aria-label={text.nav} className="stock-nav">
      {safeItems.map((item, index) => {
        const props: StockLinkProps = {
          href: item.href,
          className: 'stock-link',
          'aria-current': active === item ? 'page' : undefined,
          title: item.label,
          onClick: (event) => {
            if (
              !event.defaultPrevented &&
              event.button === 0 &&
              !event.metaKey &&
              !event.ctrlKey &&
              !event.shiftKey &&
              !event.altKey
            )
              setOpen(false);
          },
        };
        return (
          <div key={item.key}>
            {item.group &&
              (index === 0 || safeItems[index - 1].group !== item.group) && (
                <div className="stock-group" title={item.group}>
                  {!collapsed || mobile ? (
                    item.group
                  ) : (
                    <span aria-hidden="true">·</span>
                  )}
                </div>
              )}
            {renderLink ? (
              renderLink(
                item,
                <>
                  <NavigationIcon name={item.icon} />
                  <span className="stock-label">{item.label}</span>
                </>,
                props,
              )
            ) : (
              <a {...props}>
                <NavigationIcon name={item.icon} />
                <span className="stock-label">{item.label}</span>
              </a>
            )}
          </div>
        );
      })}
    </nav>
  );
  const brandNode = (
    <a
      className="stock-brand"
      href={isSafeHref(brandHref) ? brandHref : '/watchlist'}
    >
      {brand}
    </a>
  );
  return (
    <div
      className={`stock-shell ${className}`}
      data-theme={theme}
      data-collapsed={collapsed}
      lang={locale}
    >
      <a className="stock-skip" href={`#${id}`}>
        {text.skip}
      </a>
      <aside className="stock-sidebar">
        {brandNode}
        {navigation(false)}
        {footer && <div className="stock-footer">{footer}</div>}
        <button
          type="button"
          className="stock-collapse stock-button"
          title={collapsed ? text.expand : text.collapse}
          aria-label={collapsed ? text.expand : text.collapse}
          aria-expanded={!collapsed}
          onClick={() => {
            const next = !collapsed;
            setCollapsed(next);
            try {
              localStorage.setItem('stock.shell.collapsed', String(next));
            } catch {
              void 0;
            }
          }}
        >
          {collapsed ? (
            <PanelLeftOpen size={18} />
          ) : (
            <PanelLeftClose size={18} />
          )}
          <span className="stock-label">{text.collapse}</span>
        </button>
      </aside>
      <div className="stock-body">
        <header className="stock-header">
          <Dialog.Root open={open} onOpenChange={setOpen}>
            <Dialog.Trigger asChild>
              <button
                type="button"
                className="stock-mobile-trigger stock-button"
                aria-label={text.open}
              >
                <Menu size={20} />
              </button>
            </Dialog.Trigger>
            <Dialog.Portal>
              <Dialog.Overlay className="stock-overlay" />
              <Dialog.Content
                className="stock-drawer"
                data-theme={theme}
                lang={locale}
                aria-describedby={undefined}
              >
                <Dialog.Title className="stock-sr-only">
                  {text.nav}
                </Dialog.Title>
                <div className="stock-drawer-heading">
                  {brandNode}
                  <Dialog.Close asChild>
                    <button
                      type="button"
                      className="stock-button"
                      aria-label={text.close}
                    >
                      <X size={20} />
                    </button>
                  </Dialog.Close>
                </div>
                {navigation(true)}
                {footer && <div className="stock-footer">{footer}</div>}
              </Dialog.Content>
            </Dialog.Portal>
          </Dialog.Root>
          <div className="stock-header-slot">{header}</div>
        </header>
        <main
          id={id}
          tabIndex={-1}
          className={`stock-main ${contentClassName}`}
          aria-busy={loading}
        >
          {loading && (
            <div className="stock-status" role="status">
              {text.loading}…
            </div>
          )}
          {error && (
            <div className="stock-status" role="alert">
              {error}
            </div>
          )}
          {children}
        </main>
      </div>
    </div>
  );
}
