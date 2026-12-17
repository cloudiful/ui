import { useId, type ReactNode } from 'react';

type FieldControlProps = {
  id: string;
  'aria-invalid'?: true;
  'aria-describedby'?: string;
};

export interface FormFieldProps {
  label: ReactNode;
  htmlFor: string;
  layout?: 'stacked' | 'row';
  hint?: ReactNode;
  hintId?: string;
  error?: ReactNode;
  errorId?: string;
  children: ReactNode | ((props: FieldControlProps) => ReactNode);
}

function hasMessage(value: ReactNode) {
  return value != null && typeof value !== 'boolean' && value !== '';
}

export function FormField({ label, htmlFor, layout = 'stacked', hint, hintId, error, errorId, children }: FormFieldProps) {
  const id = useId();
  const renderControl = typeof children === 'function';
  const hintRef = renderControl ? hintId || `${id}-hint` : hintId;
  const errorRef = renderControl ? errorId || `${id}-error` : errorId;
  const showHint = renderControl ? hasMessage(hint) : hint != null;
  const showError = renderControl ? hasMessage(error) : error != null;
  return (
    <div className="cfui-field" data-layout={layout}>
      <label htmlFor={htmlFor}>{label}</label>
      <div className="cfui-field-body">
        {renderControl ? children({
          id: htmlFor,
          'aria-invalid': showError || undefined,
          'aria-describedby': [showHint && hintRef, showError && errorRef].filter(Boolean).join(' ') || undefined,
        }) : children}
        {showHint && <div className="cfui-field-hint" id={hintRef}>{hint}</div>}
        {showError && <div className="cfui-field-error" id={errorRef}>{error}</div>}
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
