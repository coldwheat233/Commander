import { useCallback, useRef } from 'react';
import { getCurrentWindow, LogicalSize } from '@tauri-apps/api/window';
import { useCommanderStore } from '../store/commander';

// Window grows rightward+downward only — character anchored left stays put
const COLLAPSED_W = 150;
const COLLAPSED_H = 160;
const EXPANDED_W = 360;
const EXPANDED_H = 540;

export function useDrawer() {
  const isExpanded = useCommanderStore((s) => s.isExpanded);
  const setIsExpanded = useCommanderStore((s) => s.setIsExpanded);
  const timerRef = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const expandedRef = useRef(false);
  expandedRef.current = isExpanded;

  const expand = useCallback(async () => {
    clearTimeout(timerRef.current);
    timerRef.current = setTimeout(async () => {
      if (expandedRef.current) return;
      await getCurrentWindow().setSize(new LogicalSize(EXPANDED_W, EXPANDED_H));
      setIsExpanded(true);
    }, 200);
  }, [setIsExpanded]);

  const collapse = useCallback(async () => {
    clearTimeout(timerRef.current);
    timerRef.current = setTimeout(async () => {
      if (!expandedRef.current) return;
      // Don't collapse while user is typing
      if (useCommanderStore.getState().inputFocused) return;
      setIsExpanded(false);
      await getCurrentWindow().setSize(new LogicalSize(COLLAPSED_W, COLLAPSED_H));
    }, 400);
  }, [setIsExpanded]);

  const startDrag = useCallback(async () => {
    await getCurrentWindow().startDragging();
  }, []);

  const toggle = useCallback(() => {
    if (expandedRef.current) { collapse(); } else { expand(); }
  }, [expand, collapse]);

  return { isExpanded, expand, collapse, startDrag, toggle };
}
