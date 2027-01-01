import { type Browser, chromium, type Page } from '@playwright/test';
import { type ChildProcess, spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const work = process.env.VIDEO_WORK ?? '';

/**
 * Films a visible Chromium that fills a 1920x1080 X display (see record.sh) with ffmpeg, and notes when
 * each beat starts and ends, in seconds from the start of the film.
 */
export class Recorder {
  readonly marks: Record<string, [number, number]> = {};
  private started = 0;
  private film?: ChildProcess;
  /** Settles when ffmpeg ends: undefined if the film is complete, otherwise what went wrong. */
  private filmed?: Promise<Error | undefined>;
  private constructor(
    readonly page: Page,
    private readonly browser: Browser,
  ) {}

  /** Opens the app in the state prepare.sh saved, with the accessibility tree on. */
  static async open(): Promise<Recorder> {
    const browser = await chromium.launch({
      headless: false,
      executablePath: process.env.VIDEO_CHROMIUM || undefined,
      args: ['--hide-scrollbars', '--disable-infobars'],
      ignoreDefaultArgs: ['--enable-automation'],
    });
    const context = await browser.newContext({ viewport: null, timezoneId: 'Europe/Brussels', storageState: path.join(work, 'state.json') });
    const page = await context.newPage();
    await page.goto(`http://127.0.0.1:${process.env.E2E_WEB_PORT}/`);
    await page.waitForSelector('flt-glass-pane', { state: 'attached', timeout: 60_000 });
    await page.evaluate(() => (document.querySelector('flt-semantics-placeholder') as HTMLElement)?.click());
    await page.waitForTimeout(3000);
    // After a reload the tutorial is paused.
    await page.getByRole('button', { name: 'Resume' }).click();
    // Without a window manager there is no full screen: push the browser's own toolbar off the top instead.
    const cdp = await context.newCDPSession(page);
    const { windowId } = await cdp.send('Browser.getWindowForTarget');
    const bar = await page.evaluate(() => window.outerHeight - window.innerHeight);
    await cdp.send('Browser.setWindowBounds', { windowId, bounds: { left: 0, top: -bar, width: 1920, height: 1080 + bar } });
    await page.waitForTimeout(1500);
    const size = await page.evaluate(() => `${window.innerWidth}x${window.innerHeight}`);
    if (size !== '1920x1080') throw new Error(`the page is ${size}, not 1920x1080`);
    return new Recorder(page, browser);
  }

  async roll(): Promise<void> {
    const out = path.join(work, 'take.mkv');
    this.film = spawn(
      'ffmpeg',
      ['-hide_banner', '-y', '-f', 'x11grab', '-draw_mouse', '0', '-framerate', '30', '-video_size', '1920x1080', '-i', process.env.DISPLAY ?? '',
        '-c:v', 'libx264', '-preset', 'ultrafast', '-crf', '8', '-pix_fmt', 'yuv420p', out],
      { stdio: ['pipe', 'ignore', 'pipe'] },
    );
    this.filmed = new Promise((resolve) =>
      this.film?.on('exit', (code, signal) => resolve(code === 0 ? undefined : new Error(`ffmpeg ended with ${signal ?? code}`))),
    );
    // A take that fails must not leave ffmpeg filming.
    process.once('exit', () => this.film?.kill());
    // x11grab stamps its frames with the wall clock and ffmpeg prints the first one ("start: 1766...").
    this.started = await new Promise((resolve, reject) => {
      let log = '';
      this.film?.stderr?.on('data', (d) => {
        log += d;
        const m = log.match(/start: (\d+\.\d+)/);
        if (m) resolve(Number(m[1]));
      });
      this.film?.on('exit', () => reject(new Error(log)));
    });
    await this.page.waitForTimeout(1000);
  }

  /** One beat of the film; compose_beats.py fits it to a line of the narration. */
  async beat(name: string, action: () => Promise<void>, hold = 700): Promise<void> {
    const now = () => Date.now() / 1000 - this.started;
    const from = now();
    await action();
    await this.page.waitForTimeout(hold);
    this.marks[name] = [Number(from.toFixed(3)), Number(now().toFixed(3))];
    await this.page.screenshot({ path: path.join(work, `beat-${Object.keys(this.marks).length}-${name}.png`) });
  }

  /**
   * Ends the film. Unless this was the last chapter, the next one is then started off camera and its state
   * saved, so that advance.sh can make it the starting point of the next part.
   */
  async cut({ last = false } = {}): Promise<void> {
    await this.page.waitForTimeout(1000);
    if (this.film?.exitCode === null && !this.film.signalCode) this.film.stdin?.write('q');
    const failed = await this.filmed;
    if (failed) throw failed;
    fs.writeFileSync(path.join(work, 'marks.json'), JSON.stringify(this.marks, null, 1));
    if (!last) {
      // The last one is on the card: the calendar has a Next button of its own.
      await this.page.getByRole('button', { name: 'Next', exact: true }).last().click();
      await this.page.getByRole('button', { name: 'Start next chapter' }).click();
      await this.page.waitForTimeout(3000);
      await this.page.context().storageState({ path: path.join(work, 'state-next.json') });
    }
    await this.browser.close();
  }
}
