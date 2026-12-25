import path from 'node:path';

// Used by prepare.sh, which starts the servers itself: the e2e settings without its web servers.
const work = process.env.VIDEO_WORK ?? '';
export default {
  testDir: path.join(work, 'prep'),
  outputDir: path.join(work, 'prep-results'),
  timeout: 20 * 60_000,
  expect: { timeout: 15_000 },
  workers: 1,
  reporter: [['list']],
  use: {
    browserName: 'chromium' as const,
    launchOptions: { executablePath: process.env.VIDEO_CHROMIUM || undefined },
    baseURL: `http://127.0.0.1:${process.env.E2E_WEB_PORT}`,
    viewport: { width: 1400, height: 1700 },
    screenshot: 'only-on-failure' as const,
    trace: 'off' as const,
    actionTimeout: 20_000,
  },
};
