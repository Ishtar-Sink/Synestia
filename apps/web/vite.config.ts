import { readFileSync } from 'node:fs';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

const pkg = JSON.parse(readFileSync(new URL('./package.json', import.meta.url), 'utf8')) as {
  version: string;
};

export default defineConfig({
  plugins: [react()],
  define: {
    __SYNESTIA_VERSION__: JSON.stringify(pkg.version),
    __SYNESTIA_SOURCE_URL__: JSON.stringify(
      process.env.SYNESTIA_SOURCE_URL ?? 'https://github.com/Ishtar-Sink/Synestia',
    ),
  },
  server: { port: 5173, proxy: { '/api': 'http://127.0.0.1:8080' } },
  build: { manifest: true, sourcemap: false },
  test: {
    environment: 'jsdom',
    globals: true,
    setupFiles: ['src/test/setup.ts'],
    include: ['src/**/*.test.{ts,tsx}'],
    css: { modules: { classNameStrategy: 'non-scoped' } },
  },
});
