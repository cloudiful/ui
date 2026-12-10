import { ContextMenu as NativeContextMenu, DropdownMenu as NativeDropdownMenu } from 'radix-ui';
import { forwardRef, type ComponentPropsWithoutRef, type ComponentRef } from 'react';

export const ContextMenu = NativeContextMenu.Root;
export const ContextMenuTrigger = NativeContextMenu.Trigger;
export const ContextMenuPortal = NativeContextMenu.Portal;
export const DropdownMenu = NativeDropdownMenu.Root;
export const DropdownMenuTrigger = NativeDropdownMenu.Trigger;
export const DropdownMenuPortal = NativeDropdownMenu.Portal;

export const ContextMenuContent = forwardRef<ComponentRef<typeof NativeContextMenu.Content>, ComponentPropsWithoutRef<typeof NativeContextMenu.Content>>(
  function ContextMenuContent({ className = '', ...props }, ref) {
    return <NativeContextMenu.Content {...props} ref={ref} className={`cfui-menu-content ${className}`} />;
  },
);
export const ContextMenuItem = forwardRef<ComponentRef<typeof NativeContextMenu.Item>, ComponentPropsWithoutRef<typeof NativeContextMenu.Item>>(
  function ContextMenuItem({ className = '', ...props }, ref) {
    return <NativeContextMenu.Item {...props} ref={ref} className={`cfui-menu-item ${className}`} />;
  },
);
export const ContextMenuSeparator = forwardRef<ComponentRef<typeof NativeContextMenu.Separator>, ComponentPropsWithoutRef<typeof NativeContextMenu.Separator>>(
  function ContextMenuSeparator({ className = '', ...props }, ref) {
    return <NativeContextMenu.Separator {...props} ref={ref} className={`cfui-menu-separator ${className}`} />;
  },
);
export const ContextMenuLabel = forwardRef<ComponentRef<typeof NativeContextMenu.Label>, ComponentPropsWithoutRef<typeof NativeContextMenu.Label>>(
  function ContextMenuLabel({ className = '', ...props }, ref) {
    return <NativeContextMenu.Label {...props} ref={ref} className={`cfui-menu-label ${className}`} />;
  },
);
export const DropdownMenuContent = forwardRef<ComponentRef<typeof NativeDropdownMenu.Content>, ComponentPropsWithoutRef<typeof NativeDropdownMenu.Content>>(
  function DropdownMenuContent({ className = '', ...props }, ref) {
    return <NativeDropdownMenu.Content {...props} ref={ref} className={`cfui-menu-content ${className}`} />;
  },
);
export const DropdownMenuItem = forwardRef<ComponentRef<typeof NativeDropdownMenu.Item>, ComponentPropsWithoutRef<typeof NativeDropdownMenu.Item>>(
  function DropdownMenuItem({ className = '', ...props }, ref) {
    return <NativeDropdownMenu.Item {...props} ref={ref} className={`cfui-menu-item ${className}`} />;
  },
);
export const DropdownMenuSeparator = forwardRef<ComponentRef<typeof NativeDropdownMenu.Separator>, ComponentPropsWithoutRef<typeof NativeDropdownMenu.Separator>>(
  function DropdownMenuSeparator({ className = '', ...props }, ref) {
    return <NativeDropdownMenu.Separator {...props} ref={ref} className={`cfui-menu-separator ${className}`} />;
  },
);
export const DropdownMenuLabel = forwardRef<ComponentRef<typeof NativeDropdownMenu.Label>, ComponentPropsWithoutRef<typeof NativeDropdownMenu.Label>>(
  function DropdownMenuLabel({ className = '', ...props }, ref) {
    return <NativeDropdownMenu.Label {...props} ref={ref} className={`cfui-menu-label ${className}`} />;
  },
);
