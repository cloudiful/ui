import { Button, Select } from '../controls';
import type { ReactNode } from 'react';
import type { TableDensity } from './DataTableView';

export interface TablePaginationLabels {
  previous: string;
  next: string;
  pageSize: string;
  page: (oneBasedPage: number, pageCount: number) => string;
  goToPage: (oneBasedPage: number) => string;
}

export interface TablePaginationProps {
  pageIndex: number;
  pageCount: number;
  pageSize: number;
  pageSizeOptions?: readonly number[];
  onPageChange: (index: number) => void;
  onPageSizeChange?: (size: number) => void;
  label: string;
  labels: TablePaginationLabels;
  summary?: ReactNode;
  hideSinglePageNavigation?: boolean;
  disabled?: boolean;
  density?: TableDensity;
  className?: string;
}

export function TablePagination({
  pageIndex, pageCount, pageSize, pageSizeOptions, onPageChange, onPageSizeChange,
  label, labels, summary, disabled = false, density = 'default', className = '',
  hideSinglePageNavigation = false,
}: TablePaginationProps) {
  const showPages = !hideSinglePageNavigation || pageCount > 1;
  if (!showPages && summary == null && !(onPageSizeChange && pageSizeOptions)) return null;
  const current = Math.max(0, Math.min(pageIndex, pageCount - 1));
  const pages = Array.from(new Set([0, pageCount - 1, current - 1, current, current + 1]))
    .filter(page => page >= 0 && page < pageCount).sort((a, b) => a - b);
  const sizes = Array.from(new Set([pageSize, ...(pageSizeOptions ?? [])])).filter(size => size > 0);
  return (
    <nav className={`cfui-table-pagination ${className}`} aria-label={label} data-density={density}>
      {summary != null && <div className="cfui-table-summary">{summary}</div>}
      {onPageSizeChange && pageSizeOptions && (
        <label className="cfui-table-size">{labels.pageSize}
          <Select value={pageSize} disabled={disabled} onChange={event => onPageSizeChange(Number(event.target.value))}>
            {sizes.map(size => <option key={size} value={size}>{size}</option>)}
          </Select>
        </label>
      )}
      {showPages && <div className="cfui-table-pages">
        <Button variant="ghost" disabled={disabled || pageCount === 0 || current === 0} onClick={() => onPageChange(current - 1)}>{labels.previous}</Button>
        {pages.map((page, index) => (
          <span className="cfui-table-page" key={page}>
            {index > 0 && page - pages[index - 1] > 1 && <span aria-hidden="true">…</span>}
            <Button variant="ghost" aria-label={labels.goToPage(page + 1)} aria-current={page === current ? 'page' : undefined}
              disabled={disabled} onClick={() => onPageChange(page)}>{page + 1}</Button>
          </span>
        ))}
        <Button variant="ghost" disabled={disabled || pageCount === 0 || current >= pageCount - 1} onClick={() => onPageChange(current + 1)}>{labels.next}</Button>
      </div>}
      {showPages && pageCount > 0 && <span className="cfui-table-page-status">{labels.page(current + 1, pageCount)}</span>}
    </nav>
  );
}
