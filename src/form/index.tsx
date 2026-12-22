import { useId, type ReactNode } from 'react';

type FieldControlProps = {
  id: string;
  'aria-invalid'?: true;
  'aria-describedby'?: string;
};

export interface FormFieldProps {
  label: ReactNode;
  labelAction?: ReactNode;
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

export function FormField({ label, htmlFor, layout = 'stacked', hint, hintId, error, errorId, children, labelAction }: FormFieldProps) {
  const id = useId();
  const renderControl = typeof children === 'function';
  const hintRef = renderControl ? hintId || `${id}-hint` : hintId;
  const errorRef = renderControl ? errorId || `${id}-error` : errorId;
  const showHint = renderControl ? hasMessage(hint) : hint != null;
  const showError = renderControl ? hasMessage(error) : error != null;
  return (
    <div className="cfui-field" data-layout={layout}>
      {labelAction == null ? <label htmlFor={htmlFor}>{label}</label> : (
        <div className="cfui-field-caption"><label htmlFor={htmlFor}>{label}</label>{labelAction}</div>
      )}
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

export interface SettingsLayoutProps {
  navigation?: ReactNode;
  children: ReactNode;
  footer?: ReactNode;
}

export function SettingsLayout({ navigation, children, footer }: SettingsLayoutProps) {
  return <div className="cfui-settings-layout">
    <div className="cfui-settings-columns">
      {navigation != null && <div className="cfui-settings-nav">{navigation}</div>}
      <div className="cfui-settings-content">{children}</div>
    </div>
    {footer != null && <div className="cfui-settings-footer">{footer}</div>}
  </div>;
}

export interface SettingsCardProps extends SettingsSectionProps {
  id?: string;
  icon?: ReactNode;
  compact?: boolean;
}

export function SettingsCard({ id, icon, compact, heading, ...section }: SettingsCardProps) {
  return <div id={id} className="cfui-settings-card" data-compact={compact || undefined}>
    <SettingsSection {...section} heading={icon == null ? heading : (
      <span className="cfui-field-caption"><span aria-hidden="true">{icon}</span>{heading}</span>
    )} />
  </div>;
}

export type SettingsFieldRowProps = Omit<FormFieldProps, 'layout'> | (
  Omit<FormFieldProps, 'layout' | 'htmlFor' | 'children'> & { htmlFor?: never; children: ReactNode }
);

export function SettingsFieldRow(props: SettingsFieldRowProps) {
  const id = useId();
  if (props.htmlFor !== undefined) return <FormField {...props} layout="row" />;
  const { label, labelAction, hint, error, children, hintId = `${id}-hint`, errorId = `${id}-error` } = props;
  return <div className="cfui-field" data-layout="row" role="group" aria-labelledby={id}
    aria-describedby={[hasMessage(hint) && hintId, hasMessage(error) && errorId].filter(Boolean).join(' ') || undefined}>
    <div className="cfui-field-caption"><span id={id}>{label}</span>{labelAction}</div>
    <div className="cfui-field-body">
      {children}
      {hasMessage(hint) && <div className="cfui-field-hint" id={hintId}>{hint}</div>}
      {hasMessage(error) && <div className="cfui-field-error" id={errorId}>{error}</div>}
    </div>
  </div>;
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
