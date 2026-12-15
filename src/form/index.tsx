import type { ReactNode } from 'react';

export interface FormFieldProps {
  label: ReactNode;
  htmlFor: string;
  layout?: 'stacked' | 'row';
  hint?: ReactNode;
  hintId?: string;
  error?: ReactNode;
  errorId?: string;
  children: ReactNode;
}

export function FormField({ label, htmlFor, layout = 'stacked', hint, hintId, error, errorId, children }: FormFieldProps) {
  return (
    <div className="cfui-field" data-layout={layout}>
      <label htmlFor={htmlFor}>{label}</label>
      <div className="cfui-field-body">
        {children}
        {hint != null && <div className="cfui-field-hint" id={hintId}>{hint}</div>}
        {error != null && <div className="cfui-field-error" id={errorId}>{error}</div>}
      </div>
    </div>
  );
}

export interface SettingsSectionProps {
  heading?: ReactNode;
  description?: ReactNode;
  actions?: ReactNode;
  children: ReactNode;
}

export function SettingsSection({ heading, description, actions, children }: SettingsSectionProps) {
  return (
    <section className="cfui-settings">
      {(heading != null || description != null || actions != null) && (
        <header className="cfui-settings-header">
          {(heading != null || description != null) && <div className="cfui-settings-copy">
            {heading != null && <h2>{heading}</h2>}
            {description != null && <div>{description}</div>}
          </div>}
          {actions != null && <div className="cfui-settings-actions">{actions}</div>}
        </header>
      )}
      {children}
    </section>
  );
}
