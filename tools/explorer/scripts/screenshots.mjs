import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { chromium } from '@playwright/test';
import { preview } from 'vite';

const PORT = 4174;
const BASE = `http://127.0.0.1:${PORT}`;
const ROOT = resolve(process.cwd(), '../..');
const OUT_DIR = join(ROOT, 'docs/ui/screenshots/web');
const GOLDEN = resolve(process.cwd(), 'tests/golden/screenshots.json');
const GOLDEN_TX = JSON.parse(
  readFileSync(join(ROOT, 'crates/ufc-ui/tests/golden/tx_builder.json'), 'utf8'),
);
const THEMES = ['dark', 'light'];
const WIDTH = 1280;
const HEIGHT = 900;
const UPDATE = process.env.UPDATE_WEB_SCREENSHOTS === '1';
const GATE = process.env.UFC_WEB_GOLDEN === '1';
const FRAMES = [
  'tx-inspect-dark.png',
  'tx-inspect-result-dark.png',
  'tx-inspect-light.png',
  'tx-inspect-result-light.png',
];

function loadManifest() {
  const golden = JSON.parse(readFileSync(GOLDEN, 'utf8'));
  const expected = {
    version: 1,
    canonical_os: 'linux',
    runner_image: 'ubuntu-26.04',
    algorithm: 'sha256-png',
    width: WIDTH,
    height: HEIGHT,
  };
  for (const [key, value] of Object.entries(expected)) {
    if (golden[key] !== value) {
      throw new Error(`web screenshot manifest: expected ${key}=${value}, got ${golden[key]}`);
    }
  }
  if (!golden.platforms || typeof golden.platforms !== 'object') {
    throw new Error('web screenshot manifest: missing platforms');
  }
  return golden;
}

function assertPng(name, bytes) {
  const signature = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
  if (bytes.length < 24 || !bytes.subarray(0, 8).equals(signature)) {
    throw new Error(`${name}: invalid PNG`);
  }
  const width = bytes.readUInt32BE(16);
  const height = bytes.readUInt32BE(20);
  if (width !== WIDTH || height !== HEIGHT) {
    throw new Error(`${name}: expected ${WIDTH}x${HEIGHT}, got ${width}x${height}`);
  }
}

const manifest = loadManifest();

if ((UPDATE || GATE) && process.platform !== manifest.canonical_os) {
  throw new Error(
    `web golden gate is canonical for ${manifest.canonical_os} (${manifest.runner_image}); current platform: ${process.platform}`,
  );
}
if (UPDATE && !GATE) {
  throw new Error('UPDATE_WEB_SCREENSHOTS=1 requires UFC_WEB_GOLDEN=1 on the canonical runner');
}

const server = await preview({
  logLevel: 'error',
  preview: { host: '127.0.0.1', port: PORT, strictPort: true },
});
const browser = await chromium.launch({ headless: true });
const hashes = {};

try {
  for (const theme of THEMES) {
    const context = await browser.newContext({ viewport: { width: WIDTH, height: HEIGHT } });
    const page = await context.newPage();
    await page.goto(`${BASE}/tx/inspect`, { waitUntil: 'networkidle' });
    await page.evaluate((value) => {
      localStorage.setItem('ufc-explorer-theme', value);
    }, theme);
    await page.reload({ waitUntil: 'networkidle' });

    const idle = `tx-inspect-${theme}.png`;
    const idleBytes = await page.screenshot();
    assertPng(idle, idleBytes);
    if (UPDATE) {
      mkdirSync(OUT_DIR, { recursive: true });
      writeFileSync(join(OUT_DIR, idle), idleBytes);
    }
    hashes[idle] = createHash('sha256').update(idleBytes).digest('hex');

    await page.fill('#inspect-canonical-hex', GOLDEN_TX.canonical_hex);
    await page.click('form.inspect-form button[type="submit"]');
    await page.waitForSelector('.inspect-result');
    await page.mouse.move(0, 0);
    await page.waitForTimeout(250);

    const decoded = `tx-inspect-result-${theme}.png`;
    const decodedBytes = await page.screenshot();
    assertPng(decoded, decodedBytes);
    if (UPDATE) {
      writeFileSync(join(OUT_DIR, decoded), decodedBytes);
    }
    hashes[decoded] = createHash('sha256').update(decodedBytes).digest('hex');

    await context.close();
  }
} finally {
  await browser.close();
  await new Promise((resolveClose) => server.httpServer.close(resolveClose));
}

if (FRAMES.some((name) => !hashes[name])) {
  throw new Error(`web screenshots: missing frames (${FRAMES.join(', ')})`);
}

if (UPDATE) {
  manifest.platforms[manifest.canonical_os] = hashes;
  writeFileSync(GOLDEN, `${JSON.stringify(manifest, null, 2)}\n`);
  console.log(
    `updated ${FRAMES.length} web screenshots for ${manifest.canonical_os} (${manifest.runner_image})`,
  );
} else if (GATE) {
  const expected = manifest.platforms[manifest.canonical_os];
  if (!expected) {
    console.error(
      `web screenshot golden missing for ${manifest.canonical_os} (${manifest.runner_image}); regenerate with UFC_WEB_GOLDEN=1 UPDATE_WEB_SCREENSHOTS=1 npm run screenshots`,
    );
    process.exit(1);
  }
  const mismatched = FRAMES.filter((name) => hashes[name] !== expected[name]);
  if (mismatched.length > 0) {
    console.error(`web screenshot regression on ${manifest.canonical_os}: ${mismatched.join(', ')}`);
    console.error(
      'regenerate on the canonical runner with UFC_WEB_GOLDEN=1 UPDATE_WEB_SCREENSHOTS=1 npm run screenshots',
    );
    process.exit(1);
  }
  console.log(
    `web screenshot gate passed: ${FRAMES.length} golden frames on ${manifest.canonical_os} (${manifest.runner_image})`,
  );
} else {
  const expected = manifest.platforms[process.platform];
  if (!expected) {
    console.log(
      `web screenshot structural gate passed: ${FRAMES.length} PNGs; no golden for ${process.platform}`,
    );
  } else {
    const mismatched = FRAMES.filter((name) => hashes[name] !== expected[name]);
    if (mismatched.length > 0) {
      console.error(`web screenshot regression on ${process.platform}: ${mismatched.join(', ')}`);
      console.error('regenerate with UPDATE_WEB_SCREENSHOTS=1 npm run screenshots');
      process.exit(1);
    }
    console.log(
      `web screenshot gate passed: ${FRAMES.length} golden frames on ${process.platform}`,
    );
  }
}
