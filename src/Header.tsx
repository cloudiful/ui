import type { ReactNode } from 'react';
import { HeaderPath, type HeaderPathProps } from './HeaderPath';

export interface HeaderProps {
  title?: ReactNode;
  path?: HeaderPathProps;
  navigation?: ReactNode;
  actions?: ReactNode;
  className?: string;
}

export function Header({
  title,
  path,
  navigation,
  actions,
  className = '',
}: HeaderProps) {
  const hasPath = path != null && path.items.length > 0;
  return (
    <div className={`cfui-page-header ${className}`}>
      {hasPath ? (
        <HeaderPath {...path} />
      ) : (
        title != null && <span className="cfui-header-title">{title}</span>
      )}
      {navigation != null && (
        <div className="cfui-header-navigation">{navigation}</div>
      )}
      {actions != null && <div className="cfui-header-actions">{actions}</div>}
    </div>
  );
}
