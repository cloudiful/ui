import { useLayoutEffect, useRef, useState } from 'react';
import { Button } from '../controls';

export type CopyButtonProps = {
  labels: { idle: string; copied: string; failed: string };
  disabled?: boolean;
} & ({ value: string; onCopy?: never } | { value?: string; onCopy: () => void | Promise<void> });

export function CopyButton({ value, onCopy, labels, disabled }: CopyButtonProps) {
  const request = useRef<symbol | null>(null);
  const [state, setState] = useState<'idle' | 'pending' | 'copied' | 'failed'>('idle');
  useLayoutEffect(() => {
    setState('idle');
    return () => { request.current = null; };
  }, [value]);

  async function copy() {
    if (request.current || disabled) return;
    const token = Symbol();
    request.current = token;
    setState('pending');
    try {
      if (onCopy) await onCopy();
      else await navigator.clipboard.writeText(value);
      if (request.current === token) setState('copied');
    } catch {
      if (request.current === token) setState('failed');
    } finally {
      if (request.current === token) request.current = null;
    }
  }

  return (
    <Button variant="outline" disabled={disabled} aria-disabled={disabled || state === 'pending'} aria-busy={state === 'pending'} onClick={copy}>
      <span aria-live="polite">{labels[state === 'pending' ? 'idle' : state]}</span>
    </Button>
  );
}
