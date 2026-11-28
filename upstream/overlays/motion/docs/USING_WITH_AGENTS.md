# Use Iris Motion with coding agents

Iris Motion currently provides a local browser viewer, not an MCP server or timeline animation editor. Claude and Codex can drive it using their browser tools or the installed Playwright library. Use [AGENT_GUIDE.md](AGENT_GUIDE.md) when changing the app itself.

## Open the local viewer

Double-click **Launch Motion.command**, or run `npm run preview` from this checkout after `npm run build`. The viewer is at `http://127.0.0.1:5180`. If a coding tool already has a browser connection, open that URL there. Use a separate browser context for automation so another person's browsing is not affected. Do not install or enable a global browser service automatically.

The project includes Playwright and tests at [test/local/workspace.spec.ts](../test/local/workspace.spec.ts). `npm run test:local` exercises import, theme persistence, playback, image export, compact screens, reduced motion, and absence of external HTTP requests.

## Browser workflow

Use accessible names for controls and these existing selectors for file and status fields:

| Task | Browser operation |
|---|---|
| Import a local scene | `page.locator('#file').setInputFiles('/absolute/scene.splat')` |
| Wait for import | Check `#render-state` contains `Scene ready`; read `#status` for errors |
| Confirm the loaded file | Read `#scene-name` |
| Pause / play | Button named `Pause animation` / `Play animation` |
| Change theme | `#theme`; inspect `html[data-theme]` afterward |
| Adjust playback speed | Set `#speed` and dispatch its `input` event |
| Fit the view | Click `#reset` |
| Save a PNG | Wait for the browser download, then click button named `Save image` |
| Restore the procedural scene | Button named `Restore orbit study` |

Example in an existing Playwright page:

```ts
await page.goto('http://127.0.0.1:5180');
await page.locator('#file').setInputFiles('/absolute/scene.splat');
await expect(page.locator('#render-state')).toContainText('Scene ready');
const pause = page.getByRole('button', { name: 'Pause animation' });
if (await pause.isVisible()) await pause.click();
await page.locator('#reset').click();
const downloadReady = page.waitForEvent('download');
await page.getByRole('button', { name: 'Save image' }).click();
const download = await downloadReady;
await download.saveAs('/absolute/output/scene.png');
```

Import `expect` from `@playwright/test` when using that example. Review the exported image with the coding client's image viewer. Saving a PNG captures a still frame; it does not export a video or editable animation project. Supported local scene formats are PLY, SPLAT, KSPLAT, and SPZ, up to 512 MB. Failed imports keep the previous scene. Do not claim arbitrary JavaScript or Three.js scenes can be imported as files through this viewer.

For new procedural Three.js behavior, edit `app/main.ts` as application work, then run the checks in the shared agent guide. Keep rendering local and preserve the black/white interface. Do not add remote assets, uploads, or a public server as part of authoring. The coding client's own model settings govern how it processes screenshots and other returned content.
