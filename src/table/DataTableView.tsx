import { row_getVisibleCells, column_getIsVisible } from '@tanstack/react-table/static-functions';
import type { Cell, Header, ReactTable, Row, RowData, TableFeatures } from '@tanstack/react-table';
import { Fragment, type HTMLAttributes, type ReactElement, type ReactNode, type TableHTMLAttributes, type TdHTMLAttributes, type ThHTMLAttributes } from 'react';

export type TableDensity = 'default' | 'compact';
export type TableTheme = 'light' | 'dark' | 'system';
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
  busy?: boolean;
  density?: TableDensity;
  theme?: TableTheme;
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
  table, label, emptyContent, busy = false, density = 'default', theme = 'system',
  className = '', tableProps, headerProps, renderHeader, cellProps, rowProps, wrapRow, leadingColumn, renderDetail, detailCellProps, colGroup,
}: DataTableViewProps<TFeatures, TData>) {
  const { className: tableClassName, ...nativeTableProps } = tableProps ?? {};
  const rows = table.getRowModel().rows;
  const headerGroups = table.getHeaderGroups();
  const visibleLeafCount = table.getAllLeafColumns().filter(column => column_getIsVisible(column)).length;
  const bodyColumnCount = Math.max(1, visibleLeafCount + (leadingColumn ? 1 : 0));
  return (
    <div className={`cfui-table-container ${className}`} data-density={density} data-theme={theme}>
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
            <tr><td className="cfui-table-empty" colSpan={bodyColumnCount}>{emptyContent}</td></tr>
          )}
        </tbody>
      </table>
    </div>
  );
}
