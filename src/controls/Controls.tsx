import type { ComponentProps } from 'react';

type ButtonProps = ComponentProps<'button'> & {
  variant?: 'primary' | 'secondary' | 'outline' | 'ghost' | 'destructive';
  loading?: boolean;
};

export function Button({ variant = 'primary', loading, disabled, type = 'button', className = '', children, ...props }: ButtonProps) {
  return (
    <button {...props} type={type} disabled={loading || disabled}
      aria-busy={loading || props['aria-busy']}
      className={`cfui-control-button cfui-control-${variant} ${className}`}>
      {loading ? <span className="cfui-control-pending">{children}</span> : children}
      {loading && <span aria-hidden="true" className="cfui-control-spinner" />}
    </button>
  );
}

export function Input({ className = '', ...props }: ComponentProps<'input'>) {
  return <input {...props} className={`cfui-control-field ${className}`} />;
}

export function Textarea({ className = '', ...props }: ComponentProps<'textarea'>) {
  return <textarea {...props} className={`cfui-control-field ${className}`} />;
}

export function Select({ className = '', ...props }: ComponentProps<'select'>) {
  return <select {...props} className={`cfui-control-field ${className}`} />;
}

type CheckProps = Omit<ComponentProps<'input'>, 'type' | 'role'>;

export function Checkbox({ className = '', ...props }: CheckProps) {
  return <input {...props} type="checkbox" className={`cfui-control-check ${className}`} />;
}

export function Switch({ className = '', ...props }: CheckProps) {
  return <input {...props} type="checkbox" role="switch" className={`cfui-control-switch ${className}`} />;
}

type BadgeProps = ComponentProps<'span'> & {
  tone?: 'neutral' | 'info' | 'success' | 'warning' | 'danger';
};

export function Badge({ className = '', tone = 'neutral', ...props }: BadgeProps) {
  return <span {...props} className={`cfui-control-badge cfui-control-${tone} ${className}`} />;
}

export function Label({ className = '', ...props }: ComponentProps<'label'>) {
  return <label {...props} className={`cfui-control-label ${className}`} />;
}

export function Skeleton({ className = '', ...props }: ComponentProps<'span'>) {
  return <span aria-hidden="true" {...props} className={`cfui-control-skeleton ${className}`} />;
}
