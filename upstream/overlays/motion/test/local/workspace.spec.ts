import { test, expect } from '@playwright/test';

test('local scene, themes, playback, file import and image export', async ({ page }) => {
  const remote: string[] = [];
  const errors: string[] = [];
  page.on('request', request => { if (/^https?:/.test(request.url()) && !request.url().startsWith('http://127.0.0.1:5180/')) remote.push(request.url()); });
  page.on('pageerror', error => errors.push(error.message));
  await page.goto('/');
  await expect(page.locator('#render-state')).toContainText('Ready');
  await expect(page.locator('canvas')).toBeVisible();
  await page.getByRole('button', { name: 'Pause animation' }).click();
  await expect(page.getByRole('button', { name: 'Play animation' })).toHaveAttribute('aria-pressed', 'false');
  if (await page.locator('html').getAttribute('data-theme') === 'light') await page.locator('#theme').click();
  await page.screenshot({ path: 'test-results/iris-motion-dark.png' });
  await page.locator('#theme').click();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  await page.screenshot({ path: 'test-results/iris-motion-light.png' });
  await page.reload();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  // Three synthetic Gaussian splats: no remote fixture or third-party artwork.
  const bytes = Buffer.alloc(32 * 3);
  for (let i = 0; i < 3; i++) {
    bytes.writeFloatLE((i - 1) * .5, i * 32);
    for (let axis = 0; axis < 3; axis++) bytes.writeFloatLE(.15, i * 32 + 12 + axis * 4);
    bytes.fill(220, i * 32 + 24, i * 32 + 27); bytes[i * 32 + 27] = 255;
    bytes[i * 32 + 28] = 255; bytes.fill(128, i * 32 + 29, i * 32 + 32);
  }
  await page.locator('#file').setInputFiles({ name: 'local-test.splat', mimeType: 'application/octet-stream', buffer: bytes });
  await expect(page.locator('#scene-name')).toHaveText('local-test.splat', { timeout: 20000 });
  await expect(page.locator('#render-state')).toContainText('Scene ready');
  const download = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Save image' }).click();
  const image = await download;
  expect(image.suggestedFilename()).toBe('iris-motion.png');
  await image.saveAs('test-results/export.png');
  await page.locator('#file').setInputFiles({ name: 'invalid.txt', mimeType: 'text/plain', buffer: Buffer.from('invalid') });
  await expect(page.locator('#status')).toContainText('Choose a PLY');
  await page.getByRole('button', { name: 'Restore orbit study' }).click();
  await expect(page.locator('#scene-name')).toHaveText('Orbit study');
  await page.getByRole('button', { name: 'Credits & licenses' }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
  await page.getByRole('button', { name: 'Close', exact: true }).click();
  expect(remote).toEqual([]);
  expect(errors).toEqual([]);
});

test('compact screens keep controls reachable and reduced motion starts paused', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/');
  await expect(page.getByRole('button', { name: 'Play animation' })).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.screenshot({ path: 'test-results/iris-motion-mobile.png', fullPage: true });
});
