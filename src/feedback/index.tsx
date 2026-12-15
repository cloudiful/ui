import { X } from 'lucide-react';
import type { ReactNode } from 'react';
import { Button } from '../controls';

export * from './States';
export * from './CopyButton';

export type FeedbackProps = {
  density?: 'default' | 'compact';
  tone?: 'neutral' | 'info' | 'success' | 'warning' | 'danger';
  role?: 'alert' | 'status' | 'group' | 'none';
  title?: ReactNode;
  children: ReactNode;
  action?: ReactNode;
  className?: string;
} & ({ dismissLabel: string; onDismiss: () => void } | { dismissLabel?: never; onDismiss?: never });

export function Alert({ density, tone = 'neutral', role, title, children, action, className = '', dismissLabel, onDismiss }: FeedbackProps) {
  return (
    <div role={role ?? (tone === 'danger' ? 'alert' : 'status')} data-tone={tone} data-density={density} className={`cfui-feedback ${className}`}>
      <div className="cfui-feedback-copy">
        {title != null && <div className="cfui-feedback-title">{title}</div>}
        {children}
        {action != null && <div className="cfui-feedback-action">{action}</div>}
      </div>
      {onDismiss && <Button variant="ghost" aria-label={dismissLabel} onClick={onDismiss}><X size={16} aria-hidden /></Button>}
    </div>
  );
}

export function Toast({ className = '', ...props }: FeedbackProps) {
  return <Alert {...props} className={`cfui-toast ${className}`} />;
}
