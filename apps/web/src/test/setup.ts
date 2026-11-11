import '@testing-library/jest-dom/vitest';
import { cleanup } from '@testing-library/react';
import { afterEach, beforeEach, expect, vi } from 'vitest';
import * as axeMatchers from 'vitest-axe/matchers';

expect.extend(axeMatchers);

declare global {
  var __viewportWidth: number | undefined;
  var __prefersDark: boolean | undefined;
}

function evaluateQuery(query: string): boolean {
  if (query.includes('prefers-color-scheme: dark')) return globalThis.__prefersDark === true;
  const max = /\(max-width:\s*([\d.]+)px\)/.exec(query);
  if (max?.[1]) return (globalThis.__viewportWidth ?? 1280) <= Number(max[1]);
  const min = /\(min-width:\s*([\d.]+)px\)/.exec(query);
  if (min?.[1]) return (globalThis.__viewportWidth ?? 1280) >= Number(min[1]);
  return false;
}

beforeEach(() => {
  window.scrollTo = () => undefined;
  HTMLCanvasElement.prototype.getContext = () => null;
  globalThis.__viewportWidth = undefined;
  globalThis.__prefersDark = undefined;
  window.matchMedia = (query: string) =>
    ({
      matches: evaluateQuery(query),
      media: query,
      onchange: null,
      addEventListener: () => undefined,
      removeEventListener: () => undefined,
      dispatchEvent: () => false,
    }) as unknown as MediaQueryList;
});

afterEach(() => {
  cleanup();
  localStorage.clear();
  vi.unstubAllGlobals();
  document.documentElement.setAttribute('data-theme', 'light');
});

// O jsdom não implementa a abertura modal do <dialog>.
HTMLDialogElement.prototype.showModal = function showModal(this: HTMLDialogElement) {
  this.setAttribute('open', '');
};
HTMLDialogElement.prototype.close = function close(this: HTMLDialogElement) {
  this.removeAttribute('open');
};
Element.prototype.scrollIntoView = () => undefined;
