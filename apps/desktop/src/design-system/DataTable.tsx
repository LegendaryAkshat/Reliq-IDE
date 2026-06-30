import { cn } from "@/lib/utils";
import type { ReactNode } from "react";

export interface DataTableColumn<T> {
  key: string;
  header: string;
  className?: string;
  render: (row: T, index: number) => ReactNode;
}

interface DataTableProps<T> {
  columns: DataTableColumn<T>[];
  data: T[];
  rowKey: (row: T, index: number) => string;
  selectedKey?: string;
  onRowClick?: (row: T, index: number) => void;
  stickyHeader?: boolean;
  className?: string;
}

export function DataTable<T>({
  columns,
  data,
  rowKey,
  selectedKey,
  onRowClick,
  stickyHeader = true,
  className,
}: DataTableProps<T>) {
  return (
    <div className={cn("overflow-auto", className)}>
      <table className="w-full border-collapse text-xs">
        <thead className={cn(stickyHeader && "sticky top-0 z-10")}>
          <tr className="border-b border-overlay bg-surface-raised">
            {columns.map((col) => (
              <th
                key={col.key}
                className={cn(
                  "px-4 py-2.5 text-left text-[10px] font-semibold uppercase tracking-wider text-cx-muted",
                  col.className,
                )}
              >
                {col.header}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {data.map((row, index) => {
            const key = rowKey(row, index);
            const selected = selectedKey === key;
            return (
              <tr
                key={key}
                onClick={() => onRowClick?.(row, index)}
                className={cn(
                  "border-b border-overlay transition-colors",
                  onRowClick && "cursor-pointer hover:bg-overlay-subtle",
                  selected && "bg-overlay-muted",
                )}
              >
                {columns.map((col) => (
                  <td key={col.key} className={cn("px-4 py-2.5", col.className)}>
                    {col.render(row, index)}
                  </td>
                ))}
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
