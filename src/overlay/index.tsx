import * as Radix from '@radix-ui/react-dialog';
import { X } from 'lucide-react';
import { useLayoutEffect, useRef, type ComponentProps, type ReactNode } from 'react';
import { Button } from '../controls';

type LayoutProps = {
  title: ReactNode;
  description?: ReactNode;
  children?: ReactNode;
  footer?: ReactNode;
  className?: string;
  pending?: boolean;
};

export type DialogFrameProps = LayoutProps & {
  titleId?: string;
  descriptionId?: string;
} & ({ closeLabel: string; onClose: () => void } | { closeLabel?: never; onClose?: never });

function Frame({ title, description, children, footer, className = '', closeLabel, onClose, pending }: LayoutProps & {
  closeLabel?: string;
  onClose?: () => void;
}) {
  return (
    <div className={`cfui-frame ${className}`}>
      <div className="cfui-frame-header">
        <div>
          {title}
          {description}
        </div>
        {onClose && <Button variant="ghost" disabled={pending} aria-label={closeLabel} onClick={onClose}><X size={16} aria-hidden /></Button>}
      </div>
      {children != null && <div className="cfui-frame-body">{children}</div>}
      {footer != null && <div className="cfui-frame-footer">{footer}</div>}
    </div>
  );
}

export function DialogFrame({ title, titleId, description, descriptionId, ...props }: DialogFrameProps) {
  return <Frame {...props} title={<h2 id={titleId}>{title}</h2>}
    description={description != null && <div id={descriptionId} className="cfui-frame-description">{description}</div>} />;
}

export type DialogProps = LayoutProps & Pick<ComponentProps<typeof Radix.Content>, 'onOpenAutoFocus' | 'onCloseAutoFocus'> & {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  container?: ComponentProps<typeof Radix.Portal>['container'];
  closeLabel?: string;
};

export type SheetProps = DialogProps & { side?: 'left' | 'right' | 'bottom' };

function Modal({ open, onOpenChange, container, onOpenAutoFocus, onCloseAutoFocus, title, description,
  closeLabel, pending, className = '', side, role = 'dialog', ...layout }: SheetProps & { role?: 'dialog' | 'alertdialog' }) {
  const trigger = useRef<HTMLElement | null>(null);
  const content = useRef<HTMLDivElement>(null);
  const focusedControl = useRef<HTMLElement | null>(null);
  useLayoutEffect(() => {
    const surface = content.current;
    const control = focusedControl.current;
    if (!open || !surface || !control || !surface.contains(control) || surface.closest('[aria-hidden="true"]')) return;
    const { activeElement, body } = surface.ownerDocument;
    if (pending && control.matches(':disabled') && (activeElement === control || activeElement === body)) {
      surface.focus({ preventScroll: true });
    } else if (!pending && activeElement === surface) {
      control.focus({ preventScroll: true });
    }
  }, [open, pending]);

  function block(event: Event) {
    if (pending) event.preventDefault();
  }
  return (
    <Radix.Root open={open} onOpenChange={onOpenChange}>
      <Radix.Portal container={container}>
        <Radix.Overlay className="cfui-modal-backdrop" onMouseDown={event => {
          if (pending) event.preventDefault();
        }} />
        <Radix.Content ref={content} role={role} className={`cfui-modal ${className}`} data-side={side}
          onFocusCapture={event => {
            if (event.target !== event.currentTarget && event.currentTarget.contains(event.target)) {
              focusedControl.current = event.target;
            }
          }}
          onEscapeKeyDown={block} onPointerDownOutside={block}
          onOpenAutoFocus={event => {
            trigger.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
            onOpenAutoFocus?.(event);
          }}
          onCloseAutoFocus={event => {
            onCloseAutoFocus?.(event);
            if (!event.defaultPrevented) trigger.current?.focus();
          }}>
          <Frame {...layout} pending={pending} closeLabel={closeLabel} onClose={closeLabel ? () => onOpenChange(false) : undefined}
            title={<Radix.Title>{title}</Radix.Title>}
            description={description != null && <Radix.Description asChild><div className="cfui-frame-description">{description}</div></Radix.Description>} />
        </Radix.Content>
      </Radix.Portal>
    </Radix.Root>
  );
}

export function Dialog(props: DialogProps) {
  return <Modal {...props} />;
}

export function Sheet({ side = 'right', ...props }: SheetProps) {
  return <Modal {...props} side={side} />;
}

export type ConfirmDialogProps = Omit<DialogProps, 'footer' | 'onOpenAutoFocus' | 'closeLabel'> & {
  cancelLabel: string;
  confirmLabel: string;
  destructive?: boolean;
  onConfirm: () => void;
};

export function ConfirmDialog({ cancelLabel, confirmLabel, destructive, onConfirm, ...props }: ConfirmDialogProps) {
  const cancel = useRef<HTMLButtonElement>(null);
  return (
    <Modal {...props} role="alertdialog" onOpenAutoFocus={event => {
      if (!props.pending) {
        event.preventDefault();
        cancel.current?.focus();
      }
    }} footer={<>
      <Button ref={cancel} variant="secondary" disabled={props.pending} onClick={() => props.onOpenChange(false)}>{cancelLabel}</Button>
      <Button variant={destructive ? 'destructive' : 'primary'} loading={props.pending} onClick={onConfirm}>{confirmLabel}</Button>
    </>} />
  );
}
