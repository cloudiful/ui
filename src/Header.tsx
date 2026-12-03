import type { ReactNode } from 'react';

export interface HeaderProps {
  title?: ReactNode;
  navigation?: ReactNode;
  actions?: ReactNode;
  className?: string;
}

export function Header({
  title,
  navigation,
  actions,
  className = '',
}: HeaderProps) {
  return (
    <div className={`cfui-page-header ${className}`}>
      {title != null && <span className="cfui-header-title">{title}</span>}
      {navigation != null && (
        <div className="cfui-header-navigation">{navigation}</div>
      )}
      {actions != null && <div className="cfui-header-actions">{actions}</div>}
    </div>
  );
}
