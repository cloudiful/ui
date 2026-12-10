import { forwardRef, type ComponentPropsWithoutRef } from 'react';

export type MenuTriggerButtonProps = ComponentPropsWithoutRef<'button'> & { 'aria-label': string };

export const MenuTriggerButton = forwardRef<HTMLButtonElement, MenuTriggerButtonProps>(function MenuTriggerButton(
  { type = 'button', className = '', children, ...props }, ref,
) {
  return (
    <button {...props} type={type} ref={ref} className={`cfui-menu-trigger ${className}`}>
      <svg width="16" height="16" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true" focusable="false">
        <circle cx="3" cy="8" r="1.5" /><circle cx="8" cy="8" r="1.5" /><circle cx="13" cy="8" r="1.5" />
      </svg>
      {children}
    </button>
  );
});
