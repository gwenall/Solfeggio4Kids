import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { followSystemAppearance, resolveAppearance } from './appearance';
const api = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn(), onThemeChanged: vi.fn(), theme: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: api.invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: api.listen }));
vi.mock('@tauri-apps/api/window', () => ({ getCurrentWindow: () => ({ onThemeChanged: api.onThemeChanged, theme: api.theme }) }));

describe('system appearance', () => {
  let root: { dataset: { appearance?: string }; style: { colorScheme?: string } };
  let nativeChange: (event: { payload: 'light' | 'dark' | null }) => void;
  let stop: (() => void) | undefined;
  const unsubscribe = vi.fn();
  beforeEach(() => {
    vi.clearAllMocks();
    root = { dataset: {}, style: {} };
    vi.stubGlobal('document', { documentElement: root });
    vi.stubGlobal('window', { matchMedia: () => ({ matches: false, addEventListener: vi.fn(), removeEventListener: vi.fn() }) });
    api.invoke.mockResolvedValue('dark');
    api.theme.mockResolvedValue('light');
    api.listen.mockImplementation(async (_event, callback) => { nativeChange = callback; return unsubscribe; });
    api.onThemeChanged.mockResolvedValue(unsubscribe);
  });
  afterEach(() => { stop?.(); stop = undefined; vi.unstubAllGlobals(); });

  it('honours native dark mode when WebKit and the window report light', async () => {
    stop = followSystemAppearance();
    await vi.waitFor(() => expect(root.dataset.appearance).toBe('dark'));
    expect(root.style.colorScheme).toBe('dark');
    expect(api.invoke).toHaveBeenCalledWith('system_appearance');
  });
  it('reads native dark mode even when event registration is unavailable', async () => {
    api.listen.mockRejectedValue(new Error('Events unavailable'));
    stop = followSystemAppearance();
    await vi.waitFor(() => expect(root.dataset.appearance).toBe('dark'));
    expect(api.invoke).toHaveBeenCalledWith('system_appearance');
  });
  it('switches a running interface back to light without touching notation', async () => {
    stop = followSystemAppearance();
    await vi.waitFor(() => expect(root.dataset.appearance).toBe('dark'));
    nativeChange({ payload: 'light' });
    expect(root.dataset.appearance).toBe('light');
    expect(api.invoke).toHaveBeenCalledTimes(1);
  });
  it('keeps a live native update when an older initial read finishes later', async () => {
    let finish!: (value: string) => void;
    api.invoke.mockReturnValue(new Promise(resolve => { finish = resolve; }));
    stop = followSystemAppearance();
    await vi.waitFor(() => expect(api.invoke).toHaveBeenCalled());
    nativeChange({ payload: 'light' });
    finish('dark');
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(root.dataset.appearance).toBe('light');
  });
  it('releases native listeners and ignores updates after disposal', async () => {
    stop = followSystemAppearance();
    await vi.waitFor(() => expect(root.dataset.appearance).toBe('dark'));
    stop(); stop = undefined;
    expect(unsubscribe).toHaveBeenCalledTimes(2);
    nativeChange({ payload: 'light' });
    expect(root.dataset.appearance).toBe('dark');
  });
  it('falls back to the native window, then CSS when no native preference exists', () => {
    expect(resolveAppearance(null, 'dark', false)).toBe('dark');
    expect(resolveAppearance(null, null, true)).toBe('dark');
    expect(resolveAppearance(null, null, false)).toBe('light');
    expect(resolveAppearance('light', 'dark', true)).toBe('light');
  });
});
