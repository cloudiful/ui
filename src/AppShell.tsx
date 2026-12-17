import {
  useId,
  useState,
  type ReactNode,
  type CSSProperties,
  type AnchorHTMLAttributes,
} from 'react';
import * as Dialog from '@radix-ui/react-dialog';
import { Menu, PanelLeftClose, PanelLeftOpen, X } from 'lucide-react';
import { getActiveItem, isSafeHref, type NavItem } from './navigation';
import { useSidebarResize } from './useSidebarResize';

export type LinkProps = AnchorHTMLAttributes<HTMLAnchorElement> & {
  href: string;
};
export interface AppShellLabels {
  nav: string;
  open: string;
  close: string;
  expand: string;
  collapse: string;
  skip: string;
  loading: string;
}
export interface AppShellProps {
  items: readonly NavItem[];
  pathname: string;
  children: ReactNode;
  brand?: ReactNode;
  brandHref?: string;
  header?: ReactNode;
  footer?: ReactNode;
  locale?: string;
  loading?: boolean;
  error?: ReactNode;
  className?: string;
  contentClassName?: string;
  style?: CSSProperties;
  labels?: Partial<AppShellLabels>;
  collapsed?: boolean;
  defaultCollapsed?: boolean;
  mobileDismissible?: boolean;
  mobileOpen?: boolean;
  onMobileOpenChange?: (open: boolean) => void;
  onCollapsedChange?: (collapsed: boolean) => void;
  renderLink?: (
    item: NavItem,
    children: ReactNode,
    anchorProps: LinkProps,
  ) => ReactNode;
}

export function AppShell({
  items,
  pathname,
  children,
  brand,
  brandHref = '/',
  header,
  footer,
  locale = 'en',
  loading = false,
  error,
  className = '',
  contentClassName = '',
  style,
  labels,
  collapsed: controlledCollapsed,
  defaultCollapsed = false,
  mobileDismissible = true,
  mobileOpen: controlledMobileOpen,
  onMobileOpenChange,
  onCollapsedChange,
  renderLink,
}: AppShellProps) {
  const { collapsed, setCollapsed, width, handle } = useSidebarResize(
    controlledCollapsed, defaultCollapsed,
  );
  const [uncontrolledMobileOpen, setMobileOpen] = useState(false);
  const open = controlledMobileOpen ?? uncontrolledMobileOpen;
  const setOpen = (next: boolean) => {
    if (!next && !mobileDismissible) return;
    if (controlledMobileOpen === undefined) setMobileOpen(next);
    onMobileOpenChange?.(next);
  };
  const id = useId();
  const zh = locale.startsWith('zh');
  const text = {
    ...(zh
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
        }),
    ...labels,
  };
  const active = getActiveItem(items, pathname);
  const safeItems = items.filter((item) => isSafeHref(item.href));
  const navigation = (mobile: boolean) => (
    <nav aria-label={text.nav} className="cfui-nav">
      {safeItems.map((item, index) => {
        const props: LinkProps = {
          href: item.href,
          className: 'cfui-link',
          'aria-current': active === item ? 'page' : undefined,
          'aria-label': item.label,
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
        const content = (
          <>
            <span className="cfui-icon" aria-hidden="true">
              {item.icon ?? <span className="cfui-icon-fallback">·</span>}
            </span>
            <span className="cfui-label">{item.label}</span>
          </>
        );
        return (
          <div key={item.key}>
            {item.group &&
              (index === 0 || safeItems[index - 1].group !== item.group) && (
                <div className="cfui-group" title={item.group}>
                  {!collapsed || mobile ? (
                    item.group
                  ) : (
                    <span aria-hidden="true">·</span>
                  )}
                </div>
              )}
            {renderLink ? (
              renderLink(item, content, props)
            ) : (
              <a {...props}>{content}</a>
            )}
          </div>
        );
      })}
    </nav>
  );
  const brandNode = brand != null && (
    <a className="cfui-brand" href={isSafeHref(brandHref) ? brandHref : '/'}
      title={typeof brand === 'string' ? brand : undefined}>
      <span className="cfui-brand-content">{brand}</span>
    </a>
  );
  return (
    <div
      className={`cfui-shell ${className}`}
      style={style}
      data-collapsed={collapsed}
      lang={locale}
    >
      <a className="cfui-skip" href={`#${id}`}>
        {text.skip}
      </a>
      <aside className="cfui-sidebar" style={{ width: collapsed ? undefined : width }}>
        {brandNode}
        {navigation(false)}
        {footer && <div className="cfui-footer">{footer}</div>}
        <button
          type="button"
          className="cfui-collapse cfui-button"
          title={collapsed ? text.expand : text.collapse}
          aria-label={collapsed ? text.expand : text.collapse}
          aria-expanded={!collapsed}
          onClick={() => {
            const next = !collapsed;
            if (controlledCollapsed === undefined) setCollapsed(next);
            onCollapsedChange?.(next);
          }}
        >
          {collapsed ? (
            <PanelLeftOpen size={18} />
          ) : (
            <PanelLeftClose size={18} />
          )}
          <span className="cfui-label">
            {collapsed ? text.expand : text.collapse}
          </span>
        </button>
        {!collapsed && (
          <div {...handle} className="cfui-resize"
            aria-label={zh ? '调整侧栏宽度' : 'Resize sidebar'} />
        )}
      </aside>
      <div className="cfui-body">
        <header className="cfui-header" data-empty={header == null}>
          <Dialog.Root open={open} onOpenChange={setOpen}>
            <Dialog.Trigger asChild>
              <button
                type="button"
                className="cfui-mobile-trigger cfui-button"
                aria-label={text.open}
              >
                <Menu size={20} />
              </button>
            </Dialog.Trigger>
            <Dialog.Portal>
              <Dialog.Overlay className="cfui-overlay" />
              <Dialog.Content
                className="cfui-drawer"
                style={style}
                lang={locale}
                aria-describedby={undefined}
                onEscapeKeyDown={(event) => {
                  if (!mobileDismissible) event.preventDefault();
                }}
                onInteractOutside={(event) => {
                  if (!mobileDismissible) event.preventDefault();
                }}
              >
                <Dialog.Title className="cfui-sr-only">{text.nav}</Dialog.Title>
                <div className="cfui-drawer-heading">
                  {brandNode}
                  <Dialog.Close asChild>
                    <button
                      type="button"
                      className="cfui-button"
                      aria-label={text.close}
                      disabled={!mobileDismissible}
                    >
                      <X size={20} />
                    </button>
                  </Dialog.Close>
                </div>
                {navigation(true)}
                {footer && <div className="cfui-footer">{footer}</div>}
              </Dialog.Content>
            </Dialog.Portal>
          </Dialog.Root>
          {header != null && <div className="cfui-header-slot">{header}</div>}
        </header>
        <main
          id={id}
          tabIndex={-1}
          className={`cfui-main ${contentClassName}`}
          aria-busy={loading}
        >
          {loading && (
            <div className="cfui-status" role="status">
              {text.loading}…
            </div>
          )}
          {error && (
            <div className="cfui-status" role="alert">
              {error}
            </div>
          )}
          {children}
        </main>
      </div>
    </div>
  );
}
