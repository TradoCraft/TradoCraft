import path from 'node:path';

// Used by record.sh: runs PART_DIR/record.spec.ts, which films itself (see recorder.ts).
export default {
  testDir: process.env.VIDEO_PART,
  outputDir: path.join(process.env.VIDEO_WORK ?? '', 'record-results'),
  timeout: 10 * 60_000,
  expect: { timeout: 15_000 },
  workers: 1,
  reporter: [['list']],
};
