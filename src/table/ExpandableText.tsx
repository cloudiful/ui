import { useId, useLayoutEffect, useRef, useState } from 'react';

export interface ExpandableTextProps {
  text: string;
  expandLabel: string;
  collapseLabel: string;
}

export function ExpandableText({ text, expandLabel, collapseLabel }: ExpandableTextProps) {
  const id = useId();
  const content = useRef<HTMLSpanElement>(null);
  const [expanded, setExpanded] = useState(false);
  const [overflow, setOverflow] = useState(false);
  useLayoutEffect(() => {
    const node = content.current!;
    const measure = () => {
      const clipped = node.scrollHeight > Math.ceil(parseFloat(getComputedStyle(node).lineHeight) * 2);
      setOverflow(clipped);
      if (!clipped) setExpanded(false);
    };
    const observer = new ResizeObserver(measure);
    observer.observe(node);
    setExpanded(false);
    measure();
    return () => observer.disconnect();
  }, [text]);
  return (
    <span className="cfui-expandable" onClick={event => event.stopPropagation()} onKeyDown={event => event.stopPropagation()}>
      <span ref={content} id={id} data-collapsed={!expanded || undefined}>{text}</span>
      {overflow && <button type="button" aria-expanded={expanded} aria-controls={id} onClick={() => setExpanded(!expanded)}>
        {expanded ? collapseLabel : expandLabel}
      </button>}
    </span>
  );
}
