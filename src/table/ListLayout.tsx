import type { ReactNode } from 'react';

export interface ListLayoutProps {
  toolbar?: ReactNode;
  children: ReactNode;
  pagination?: ReactNode;
}

export function ListLayout({ toolbar, children, pagination }: ListLayoutProps) {
  return (
    <div className="cfui-list-layout">
      {toolbar != null && <div className="cfui-list-toolbar">{toolbar}</div>}
      <div className="cfui-list-body">{children}</div>
      {pagination}
    </div>
  );
}
