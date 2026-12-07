import { row_getVisibleCells, column_getIsVisible } from '@tanstack/react-table/static-functions';
import type { Cell, Header, ReactTable, Row, RowData, TableFeatures } from '@tanstack/react-table';
import type { HTMLAttributes, ReactNode, TableHTMLAttributes, TdHTMLAttributes, ThHTMLAttributes } from 'react';

export type TableDensity = 'default' | 'compact';
export type TableTheme = 'light' | 'dark' | 'system';
export type NativeTableProps<T> = T & { [key: `data-${string}`]: string | number | boolean | undefined };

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
  cellProps?: (cell: Cell<TFeatures, TData>) => NativeTableProps<TdHTMLAttributes<HTMLTableCellElement>>;
  rowProps?: (row: Row<TFeatures, TData>) => NativeTableProps<HTMLAttributes<HTMLTableRowElement>>;
  colGroup?: ReactNode;
}

export function DataTableView<TFeatures extends TableFeatures, TData extends RowData>({
  table, label, emptyContent, busy = false, density = 'default', theme = 'system',
  className = '', tableProps, headerProps, cellProps, rowProps, colGroup,
}: DataTableViewProps<TFeatures, TData>) {
  const rows = table.getRowModel().rows;
  return (
    <div className={`cfui-table-container ${className}`} data-density={density} data-theme={theme}>
      <table {...tableProps} className={`cfui-table ${tableProps?.className ?? ''}`} aria-label={label} aria-busy={busy}>
        {colGroup}
        <thead>
          {table.getHeaderGroups().map(group => (
            <tr key={group.id}>
              {group.headers.map(header => (
                <th key={header.id} {...headerProps?.(header)} colSpan={header.colSpan}>
                  {header.isPlaceholder ? null : <table.FlexRender header={header} />}
                </th>
              ))}
            </tr>
          ))}
        </thead>
        <tbody>
          {rows.length ? rows.map(row => (
            <tr key={row.id} {...rowProps?.(row)}>
              {row_getVisibleCells(row).map(cell => (
                <td key={cell.id} {...cellProps?.(cell)}><table.FlexRender cell={cell} /></td>
              ))}
            </tr>
          )) : (
            <tr><td className="cfui-table-empty" colSpan={Math.max(1, table.getAllLeafColumns().filter(column => column_getIsVisible(column)).length)}>{emptyContent}</td></tr>
          )}
        </tbody>
      </table>
    </div>
  );
}
