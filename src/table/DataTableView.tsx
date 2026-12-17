import { row_getVisibleCells, column_getIsVisible } from '@tanstack/react-table/static-functions';
import type { Cell, Header, ReactTable, Row, RowData, TableFeatures } from '@tanstack/react-table';
import { EmptyState, ErrorState, LoadingState } from '../feedback';
import { Fragment, isValidElement, useLayoutEffect, useRef, useState, type CSSProperties, type HTMLAttributes, type ReactElement, type ReactNode, type TableHTMLAttributes, type TdHTMLAttributes, type ThHTMLAttributes } from 'react';

export type TableDensity = 'default' | 'compact';
export type NativeTableProps<T> = T & { [key: `data-${string}`]: string | number | boolean | undefined };

export interface DataTableLeadingColumn<TFeatures extends TableFeatures, TData extends RowData> {
  header: ReactNode;
  cell: (row: Row<TFeatures, TData>) => ReactNode;
  headerProps?: NativeTableProps<Omit<ThHTMLAttributes<HTMLTableCellElement>, 'colSpan' | 'rowSpan'>>;
  cellProps?: (row: Row<TFeatures, TData>) => NativeTableProps<Omit<TdHTMLAttributes<HTMLTableCellElement>, 'colSpan' | 'rowSpan'>>;
}

export type DataTableRowWrapper<TFeatures extends TableFeatures, TData extends RowData> = (
  row: Row<TFeatures, TData>, rowElement: ReactElement<HTMLAttributes<HTMLTableRowElement>, 'tr'>,
) => ReactNode;

export interface DataTableViewProps<TFeatures extends TableFeatures, TData extends RowData> {
  table: ReactTable<TFeatures, TData>;
  label: string;
  emptyContent: ReactNode;
  loadingContent?: ReactNode;
  busy?: boolean;
  fill?: boolean;
  maxHeight?: CSSProperties['maxHeight'];
  density?: TableDensity;
  className?: string;
  tableProps?: NativeTableProps<TableHTMLAttributes<HTMLTableElement>>;
  headerProps?: (header: Header<TFeatures, TData>) => NativeTableProps<ThHTMLAttributes<HTMLTableCellElement>>;
  renderHeader?: (header: Header<TFeatures, TData>) => ReactNode;
  cellProps?: (cell: Cell<TFeatures, TData>) => NativeTableProps<TdHTMLAttributes<HTMLTableCellElement>>;
  rowProps?: (row: Row<TFeatures, TData>) => NativeTableProps<HTMLAttributes<HTMLTableRowElement>>;
  wrapRow?: DataTableRowWrapper<TFeatures, TData>;
  leadingColumn?: DataTableLeadingColumn<TFeatures, TData>;
  renderDetail?: (row: Row<TFeatures, TData>) => ReactNode;
  detailCellProps?: (row: Row<TFeatures, TData>) => NativeTableProps<Omit<TdHTMLAttributes<HTMLTableCellElement>, 'colSpan' | 'rowSpan'>>;
  colGroup?: ReactNode;
}

export function DataTableView<TFeatures extends TableFeatures, TData extends RowData>({
  table, label, emptyContent, loadingContent, busy = false, density = 'default', fill = false, maxHeight,
  className = '', tableProps, headerProps, renderHeader, cellProps, rowProps, wrapRow, leadingColumn, renderDetail, detailCellProps, colGroup,
}: DataTableViewProps<TFeatures, TData>) {
  const { className: tableClassName, ...nativeTableProps } = tableProps ?? {};
  const rows = table.getRowModel().rows;
  const headerGroups = table.getHeaderGroups();
  const visibleLeafCount = table.getAllLeafColumns().filter(column => column_getIsVisible(column)).length;
  const bodyColumnCount = Math.max(1, visibleLeafCount + (leadingColumn ? 1 : 0));
  const message = busy ? loadingContent ?? emptyContent : emptyContent;
  const directState = isValidElement(message) &&
    (message.type === EmptyState || message.type === ErrorState || message.type === LoadingState);
  const container = useRef<HTMLDivElement>(null);
  const [overflow, setOverflow] = useState(false);
  useLayoutEffect(() => {
    const port = container.current!;
    const grid = port.querySelector('table')!;
    const edges = () => {
      const end = port.scrollWidth - port.clientWidth;
      const left = getComputedStyle(port).direction === 'rtl' ? end + port.scrollLeft : port.scrollLeft;
      port.toggleAttribute('data-more-left', left > 0.5);
      port.toggleAttribute('data-more-right', left < end - 0.5);
    };
    const measure = () => {
      port.style.setProperty('--cfui-port-width', `${port.clientWidth}px`);
      port.style.setProperty('--cfui-header-height', `${grid.tHead?.offsetHeight ?? 0}px`);
      setOverflow(port.scrollWidth > port.clientWidth || port.scrollHeight > port.clientHeight);
      edges();
    };
    const observer = new ResizeObserver(measure);
    observer.observe(port);
    observer.observe(grid);
    if (grid.tHead) observer.observe(grid.tHead);
    measure();
    port.addEventListener('scroll', edges);
    return () => {
      observer.disconnect();
      port.removeEventListener('scroll', edges);
    };
  }, []);
  return (
    <div ref={container} className={`cfui-table-container ${className}`} data-density={density}
      style={{ maxHeight }} data-fill={fill || undefined} data-bounded={fill || maxHeight != null || undefined}
      role={overflow ? 'region' : undefined} aria-label={overflow ? label : undefined} tabIndex={overflow ? 0 : undefined}>
      <table className={`cfui-table ${tableClassName ?? ''}`} aria-label={label} aria-busy={busy} {...nativeTableProps}>
        {colGroup}
        <thead>
          {headerGroups.map((group, groupIndex) => (
            <tr key={group.id}>
              {groupIndex === 0 && leadingColumn && (
                <th {...leadingColumn.headerProps} rowSpan={Math.max(1, headerGroups.length)}>{leadingColumn.header}</th>
              )}
              {group.headers.map(header => (
                <th key={header.id} {...headerProps?.(header)} colSpan={header.colSpan}>
                  {header.isPlaceholder ? null : renderHeader ? renderHeader(header) : <table.FlexRender header={header} />}
                </th>
              ))}
            </tr>
          ))}
        </thead>
        <tbody>
          {rows.length ? rows.map(row => {
            const detail = renderDetail?.(row);
            const showDetail = detail !== null && detail !== undefined && typeof detail !== 'boolean';
            const rowElement = (
              <tr {...rowProps?.(row)}>
                {leadingColumn && <td {...leadingColumn.cellProps?.(row)}>{leadingColumn.cell(row)}</td>}
                {row_getVisibleCells(row).map(cell => (
                  <td key={cell.id} {...cellProps?.(cell)}><table.FlexRender cell={cell} /></td>
                ))}
              </tr>
            );
            return (
              <Fragment key={row.id}>
                {wrapRow ? wrapRow(row, rowElement) : rowElement}
                {showDetail && (
                  <tr><td {...detailCellProps?.(row)} colSpan={bodyColumnCount}>{detail}</td></tr>
                )}
              </Fragment>
            );
          }) : (
            <tr><td className="cfui-table-empty" colSpan={bodyColumnCount}>
              {directState ? message : <div className="cfui-table-message">{message}</div>}
            </td></tr>
          )}
        </tbody>
      </table>
    </div>
  );
}
