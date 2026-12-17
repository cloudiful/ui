import { useEffect, useRef, useState, type HTMLAttributes } from 'react';

const min = 160;
const max = 320;
const widthKey = 'cloudiful.ui.sidebar.width';
const collapsedKey = 'cloudiful.ui.sidebar.collapsed';

function save(key: string, value?: number | boolean) {
  try {
    if (value === undefined) localStorage.removeItem(key);
    else localStorage.setItem(key, String(value));
  } catch {
    return;
  }
}

function clamp(value: number) {
  return Math.max(min, Math.min(max, Math.round(value)));
}

export function useSidebarResize(controlled: boolean | undefined, initial: boolean) {
  const [preference, setPreference] = useState(initial);
  const collapsed = controlled ?? preference;
  const [width, setWidth] = useState<number>();
  const [preview, setPreview] = useState<number>();
  const [responsive, setResponsive] = useState(176);
  const drag = useRef<{ id: number; x: number; start: number } | null>(null);

  useEffect(() => {
    try {
      const saved = localStorage.getItem(widthKey);
      const value = Number(saved);
      if (String(value) === saved && clamp(value) === value) setWidth(value);
      const state = localStorage.getItem(collapsedKey);
      if (state === 'true' || state === 'false') setPreference(state === 'true');
    } catch {
      return;
    }
  }, []);

  function cancel() {
    drag.current = null;
    setPreview(undefined);
  }

  useEffect(() => {
    function resize() {
      setResponsive(Math.round(Math.min(208, Math.max(176, innerWidth * 0.15))));
      if (collapsed || innerWidth <= 767) cancel();
    }
    resize();
    window.addEventListener('resize', resize);
    return () => window.removeEventListener('resize', resize);
  }, [collapsed]);

  function commit(value?: number) {
    cancel();
    setWidth(value);
    save(widthKey, value);
  }

  const current = preview ?? width ?? responsive;
  const handle: HTMLAttributes<HTMLDivElement> = {
    role: 'separator',
    tabIndex: 0,
    'aria-orientation': 'vertical',
    'aria-valuemin': min,
    'aria-valuemax': max,
    'aria-valuenow': current,
    onPointerDown(event) {
      if (event.button !== 0 || !event.isPrimary || drag.current) return;
      event.preventDefault();
      event.currentTarget.setPointerCapture(event.pointerId);
      drag.current = { id: event.pointerId, x: event.clientX, start: current };
    },
    onPointerMove(event) {
      const active = drag.current;
      if (active?.id === event.pointerId)
        setPreview(clamp(active.start + event.clientX - active.x));
    },
    onPointerUp(event) {
      const active = drag.current;
      if (active?.id !== event.pointerId) return;
      if (event.clientX === active.x) cancel();
      else commit(clamp(active.start + event.clientX - active.x));
    },
    onLostPointerCapture(event) {
      if (drag.current?.id === event.pointerId) cancel();
    },
    onPointerCancel(event) {
      if (drag.current?.id === event.pointerId) cancel();
    },
    onDoubleClick: () => commit(),
    onKeyDown(event) {
      if (event.nativeEvent.isComposing) return;
      switch (event.key) {
        case 'ArrowLeft': commit(clamp(current - 8)); break;
        case 'ArrowRight': commit(clamp(current + 8)); break;
        case 'Home': commit(min); break;
        case 'End': commit(max); break;
        case 'Enter': commit(); break;
        default: return;
      }
      event.preventDefault();
    },
  };

  function setCollapsed(next: boolean) {
    setPreference(next);
    save(collapsedKey, next);
  }

  return { collapsed, setCollapsed, width: preview ?? width, handle };
}
