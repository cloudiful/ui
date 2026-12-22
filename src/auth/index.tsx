import type { ComponentProps, ReactNode } from 'react';
import { ArrowUpRight, Blocks, CircleUserRound, TriangleAlert } from 'lucide-react';
import { Button, Checkbox } from '../controls';

export interface ClientIdentityProps {
  name: string;
  host?: string;
  badge?: ReactNode;
  children?: ReactNode;
}

export function ClientIdentity({ name, host, badge, children }: ClientIdentityProps) {
  return <div className="cfui-client">
    <div className="cfui-client-summary">
      <span className="cfui-client-icon"><Blocks size={20} aria-hidden="true" /></span>
      <div>
        <div className="cfui-client-name"><strong><bdi>{name}</bdi></strong>{badge}</div>
        {host && <bdi dir="ltr" className="cfui-client-host">{host}</bdi>}
      </div>
    </div>
    {children}
  </div>;
}

export interface ConsentPageProps {
  heading: ReactNode;
  client: ClientIdentityProps;
  account: ReactNode;
  redirectLabel: ReactNode;
  redirectUri: string;
  notice?: ReactNode;
  children: ReactNode;
  details?: ReactNode;
  status?: ReactNode;
  error?: ReactNode;
  approveLabel: ReactNode;
  denyLabel: ReactNode;
  approveDisabled?: boolean;
  pending?: 'approve' | 'deny' | null;
  onApprove: () => void;
  onDeny: () => void;
}

export function ConsentPage({ heading, client, account, redirectLabel, redirectUri, notice, children,
  details, status, error, approveLabel, denyLabel, approveDisabled, pending, onApprove, onDeny }: ConsentPageProps) {
  return <main className="cfui-consent">
    <div className="cfui-consent-body">
      <header className="cfui-consent-header">
        <h1>{heading}</h1>
        <div className="cfui-consent-meta"><CircleUserRound size={16} aria-hidden="true" /><div>{account}</div></div>
      </header>
      <section className="cfui-consent-identity">
        <ClientIdentity {...client} />
        <div className="cfui-consent-meta"><ArrowUpRight size={16} aria-hidden="true" /><div>{redirectLabel} <bdi dir="ltr">{redirectUri}</bdi></div></div>
        {notice != null && <div className="cfui-consent-notice">{notice}</div>}
      </section>
      <fieldset disabled={!!pending} className="cfui-consent-fields">{children}</fieldset>
      {details != null && <div className="cfui-consent-details">{details}</div>}
      {error != null && <div role="alert" className="cfui-auth-danger cfui-consent-error">{error}</div>}
      <footer className="cfui-consent-actions">
        <span role="status">{status}</span>
        <Button variant="outline" disabled={!!pending} loading={pending === 'deny'} onClick={onDeny}>{denyLabel}</Button>
        <Button disabled={!!pending || approveDisabled} loading={pending === 'approve'} onClick={onApprove}>{approveLabel}</Button>
      </footer>
    </div>
  </main>;
}

export interface PermissionListProps {
  legend: ReactNode;
  children: ReactNode;
  disabled?: boolean;
}

export function PermissionList({ legend, children, disabled }: PermissionListProps) {
  return <fieldset className="cfui-permissions" disabled={disabled}>
    <legend>{legend}</legend>
    {children}
  </fieldset>;
}

export type PermissionOptionProps = Omit<ComponentProps<typeof Checkbox>, 'children'> & {
  children: ReactNode;
  destructive?: boolean;
};

export function PermissionOption({ children, destructive, ...input }: PermissionOptionProps) {
  return <label className="cfui-permission">
    <Checkbox {...input} />
    <span className={destructive ? 'cfui-auth-danger' : undefined}>{children}</span>
    {destructive && <TriangleAlert className="cfui-auth-danger" size={16} aria-hidden="true" />}
  </label>;
}

export interface AuthorizedAppsProps {
  label: string;
  filters?: ReactNode;
  actions?: ReactNode;
  children: ReactNode;
  pagination?: ReactNode;
}

export function AuthorizedApps({ label, filters, actions, children, pagination }: AuthorizedAppsProps) {
  return <section aria-label={label} className="cfui-authorized-apps">
    {(filters != null || actions != null) && <div className="cfui-apps-toolbar">
      {filters}
      {actions != null && <div className="cfui-apps-actions">{actions}</div>}
    </div>}
    {children}
    {pagination}
  </section>;
}
