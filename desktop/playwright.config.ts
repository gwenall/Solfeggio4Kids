import { defineConfig } from '@playwright/test';
export default defineConfig({
  testDir: './tests/e2e', timeout: 120_000, workers: 1,
  use: { viewport: { width: 1440, height: 1000 }, headless: true,
    launchOptions: { executablePath: process.env.CHROMIUM_PATH || '/usr/bin/chromium', args: ['--no-sandbox', '--allow-file-access-from-files', '--disable-dev-shm-usage'] } },
  outputDir: '../tests/artifacts/browser', reporter: 'list',
});
