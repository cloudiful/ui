import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import type { SheetProps } from '../overlay';
import { Button } from '../controls';
import { ChevronDown } from 'lucide-react';

export interface FilterBarAdvanced {
  content: ReactNode;
  renderSheet?: (props: Pick<SheetProps, 'open' | 'onOpenChange' | 'title' | 'side' | 'children' | 'onCloseAutoFocus'>) => ReactNode;
  label: string;
  expanded: boolean;
  onExpandedChange: (expanded: boolean) => void;
  appliedCount: number;
  appliedCountLabel: (count: number) => string;
}

export interface FilterBarProps {
  label: string;
  children: ReactNode;
  actions?: ReactNode;
  advanced?: FilterBarAdvanced;
  className?: string;
}

export function FilterBar({
  label,
  children,
  actions,
  advanced,
  className = '',
}: FilterBarProps) {
  const panelId = useId();
  const bar = useRef<HTMLDivElement>(null);
  const toggle = useRef<HTMLButtonElement>(null);
  const [narrow, setNarrow] = useState(false);
  const responsive = advanced?.renderSheet != null;
  useEffect(() => {
    if (!responsive || !bar.current || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(([entry]) => setNarrow(entry.contentRect.width <= 640));
    observer.observe(bar.current);
    return () => observer.disconnect();
  }, [responsive]);
  const renderSheet = narrow ? advanced?.renderSheet : undefined;
  const expanded = advanced?.expanded ?? false;
  const appliedCount = advanced?.appliedCount ?? 0;

  return (
    <div
      ref={bar}
      className={`cfui-filter ${className}`}
      role="group"
      aria-label={label}
    >
      <div className="cfui-filter-row">
        <div className="cfui-filter-basic">{children}</div>
        {advanced != null && (
          <Button
            variant="secondary"
            className="cfui-filter-toggle"
            aria-expanded={expanded}
            ref={toggle}
            aria-haspopup={renderSheet ? 'dialog' : undefined}
            aria-controls={renderSheet ? undefined : panelId}
            onClick={() => advanced.onExpandedChange(!expanded)}
          >
            <span className="cfui-filter-toggle-label">{advanced.label}</span>
            {appliedCount > 0 && (
              <span
                className="cfui-filter-badge"
                aria-label={advanced.appliedCountLabel(appliedCount)}
              >
                {appliedCount}
              </span>
            )}
            <ChevronDown
              className="cfui-filter-chevron"
              size={14}
              aria-hidden="true"
            />
          </Button>
        )}
        {actions != null && (
          <div className="cfui-filter-actions">{actions}</div>
        )}
      </div>
      {advanced && (renderSheet ? renderSheet({
        side: 'bottom',
        open: expanded,
        onOpenChange: advanced.onExpandedChange,
        title: advanced.label,
        children: advanced.content,
        onCloseAutoFocus: event => {
          event.preventDefault();
          toggle.current?.focus();
        },
      }) : (
        <div id={panelId} className="cfui-filter-panel" hidden={!expanded}>
          {advanced.content}
        </div>
      ))}
    </div>
  );
}
