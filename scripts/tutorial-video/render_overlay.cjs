// render_overlay.cjs SCENE_HTML TIMELINE_JSON OUT_DIR: draw the captions and title cards as transparent 1080p
// pictures, one per frame that differs from the previous one, and list them with their durations in
// OUT_DIR/list.txt (ffmpeg's concat format, 30 fps).
const fs = require('node:fs'); const path = require('node:path');
const { chromium } = require(require.resolve('@playwright/test', { paths: [`${__dirname}/../../e2e`] }));
(async () => {
  const [scene, timeline, out] = process.argv.slice(2); const tl = JSON.parse(fs.readFileSync(timeline, 'utf8'));
  fs.mkdirSync(out, { recursive: true });
  const browser = await chromium.launch({ executablePath: process.env.VIDEO_CHROMIUM || undefined });
  const open = async () => {
    const page = await browser.newPage({ viewport: { width: 1920, height: 1080 } });
    await page.addInitScript((spec) => { window.__CV_SPEC = spec; }, { timeline: tl, duration: tl.total });
    page.on('pageerror', (e) => { console.error(e); process.exit(1); });
    await page.goto(`file://${fs.realpathSync(scene)}`);
    return page;
  };
  const pages = await Promise.all([open(), open(), open(), open()]);
  const n = Math.round(tl.total * 30);
  const starts = await pages[0].evaluate(async (count) => {
    const res = []; let key;
    for (let i = 0; i < count; i++) {
      await window.craftvideo.seek(i / 30);
      const now = [...document.querySelectorAll('[style]')].map((e) => e.style.cssText).join('|');
      if (now !== key) { res.push(i); key = now; }
    }
    return res;
  }, n);
  const name = (i) => `f${String(i).padStart(5, '0')}.png`; let k = 0;
  await Promise.all(pages.map(async (page) => {
    while (k < starts.length) {
      const i = starts[k++];
      await page.evaluate((t) => window.craftvideo.seek(t), i / 30);
      await page.screenshot({ omitBackground: true, path: path.join(out, name(i)) });
    }
  }));
  await browser.close();
  const lines = starts.map((i, j) => `file '${name(i)}'\nduration ${(((starts[j + 1] ?? n) - i) / 30).toFixed(6)}\n`);
  fs.writeFileSync(path.join(out, 'list.txt'), `ffconcat version 1.0\n${lines.join('')}file '${name(starts.at(-1))}'\n`);
  console.log(`overlay: ${n} frames, ${starts.length} drawn`);
})();
