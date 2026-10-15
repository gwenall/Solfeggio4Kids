import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow, type Theme } from '@tauri-apps/api/window';

/** Linux may expose a dark desktop preference while WebKit still reports light. */
export function resolveAppearance(native: Theme | null, windowTheme: Theme | null, mediaDark: boolean): Theme {
  return native ?? windowTheme ?? (mediaDark ? 'dark' : 'light');
}

export function followSystemAppearance(): () => void {
  const media = window.matchMedia('(prefers-color-scheme: dark)');
  let native: Theme | null = null;
  let windowTheme: Theme | null = null;
  let disposed = false;
  let nativeRevision = 0;
  let windowRevision = 0;
  const subscriptions: UnlistenFn[] = [];
  const apply = () => {
    if (disposed) return;
    const appearance = resolveAppearance(native, windowTheme, media.matches);
    document.documentElement.dataset.appearance = appearance;
    document.documentElement.style.colorScheme = appearance;
  };
  const keep = (unsubscribe: UnlistenFn) => {
    if (disposed) unsubscribe(); else subscriptions.push(unsubscribe);
  };
  media.addEventListener('change', apply);
  apply(); // Paint the browser preference immediately, before mounting Svelte.

  void (async () => {
    try {
      keep(await listen<Theme | null>('system-appearance-changed', ({ payload }) => {
        nativeRevision++; native = payload; apply();
      }));
    } catch { /* Still read the preference if subscription is unavailable. */ }
    if (disposed) return;
    try {
      const revision = nativeRevision;
      const initial = await invoke<Theme | null>('system_appearance');
      if (revision === nativeRevision) { native = initial; apply(); }
    } catch { /* Plain browser preview: use native window / CSS preference. */ }
  })();
  void (async () => {
    try {
      const currentWindow = getCurrentWindow();
      try {
        keep(await currentWindow.onThemeChanged(({ payload }) => {
          windowRevision++; windowTheme = payload; apply();
        }));
      } catch { /* Initial native theme remains useful without a listener. */ }
      if (disposed) return;
      const revision = windowRevision;
      const initial = await currentWindow.theme();
      if (revision === windowRevision) { windowTheme = initial; apply(); }
    } catch { /* No native window in the browser preview. */ }
  })();

  return () => {
    disposed = true;
    media.removeEventListener('change', apply);
    subscriptions.splice(0).forEach(unsubscribe => unsubscribe());
  };
}
