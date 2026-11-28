import { defineConfig } from '@playwright/test';
export default defineConfig({
  testDir: './test/local',
  workers: 1,
  use: { baseURL: 'http://127.0.0.1:5180', channel: 'chrome', headless: true, viewport: { width: 1440, height: 900 } },
  webServer: { command: 'npm run preview', url: 'http://127.0.0.1:5180', reuseExistingServer: true },
});
