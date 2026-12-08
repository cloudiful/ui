import { useId, type ReactNode } from 'react';
import { ChevronDown } from 'lucide-react';

export interface FilterBarAdvanced {
  content: ReactNode;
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
  theme?: 'light' | 'dark' | 'system';
  className?: string;
}

export function FilterBar({
  label,
  children,
  actions,
  advanced,
  theme = 'system',
  className = '',
}: FilterBarProps) {
  const panelId = useId();
  const expanded = advanced?.expanded ?? false;
  const appliedCount = advanced?.appliedCount ?? 0;

  return (
    <div
      className={`cfui-filter ${className}`}
      data-theme={theme}
      role="group"
      aria-label={label}
    >
      <div className="cfui-filter-row">
        <div className="cfui-filter-basic">{children}</div>
        {advanced != null && (
          <button
            type="button"
            className="cfui-filter-toggle"
            aria-expanded={expanded}
            aria-controls={panelId}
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
          </button>
        )}
        {actions != null && (
          <div className="cfui-filter-actions">{actions}</div>
        )}
      </div>
      {advanced != null && (
        <div id={panelId} className="cfui-filter-panel" hidden={!expanded}>
          {advanced.content}
        </div>
      )}
    </div>
  );
}
