import { ContextMenu, Slot } from 'radix-ui';
import { forwardRef, type ComponentPropsWithoutRef, type ComponentRef, type HTMLAttributes, type JSX, type ReactElement } from 'react';

export type RowContextMenuTriggerProps = Omit<ComponentPropsWithoutRef<typeof ContextMenu.Trigger>, 'asChild' | 'children'> & {
  children: ReactElement<HTMLAttributes<HTMLElement>, keyof JSX.IntrinsicElements>;
};

type ProxyProps = HTMLAttributes<HTMLElement> & {
  children: RowContextMenuTriggerProps['children'];
  hostStyle?: HTMLAttributes<HTMLElement>['style'];
};

const RowTriggerProxy = forwardRef<HTMLElement, ProxyProps>(function RowTriggerProxy(
  { children, onContextMenu, onPointerDown, style, hostStyle, ...props }, ref,
) {
  return (
    <Slot.Root
      {...props}
      ref={ref}
      style={{ ...style, WebkitTouchCallout: 'default', ...hostStyle }}
      onContextMenu={event => {
        const nativeEvent = event.nativeEvent;
        if (event.defaultPrevented || ('pointerType' in nativeEvent && (nativeEvent.pointerType === 'touch' || nativeEvent.pointerType === 'pen'))) return;
        const target = event.target;
        if (target instanceof Element) {
          const protectedTarget = target.closest('a[href],button,input,textarea,select,[role="textbox"],[role="menu"],[role="listbox"],[role="button"]');
          if (protectedTarget && event.currentTarget.contains(protectedTarget)) return;
          const editable = target.closest('[contenteditable]');
          if (editable && editable.getAttribute('contenteditable') !== 'false') return;
        }
        if (event.currentTarget.ownerDocument.getSelection()?.toString()) return;
        onContextMenu?.(event);
      }}
      onPointerDown={event => {
        if (!event.defaultPrevented && event.pointerType === 'mouse') onPointerDown?.(event);
      }}
    >
      {children}
    </Slot.Root>
  );
});

export const RowContextMenuTrigger = forwardRef<ComponentRef<typeof ContextMenu.Trigger>, RowContextMenuTriggerProps>(
  function RowContextMenuTrigger({ children, style, ...props }, ref) {
    return (
      <ContextMenu.Trigger {...props} style={style} asChild ref={ref}>
        <RowTriggerProxy hostStyle={style}>{children}</RowTriggerProxy>
      </ContextMenu.Trigger>
    );
  },
);
