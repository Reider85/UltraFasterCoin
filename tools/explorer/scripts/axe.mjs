import AxeBuilder from '@axe-core/playwright';
import { chromium } from '@playwright/test';
import { preview } from 'vite';

const PORT = 4173;
const BASE = `http://127.0.0.1:${PORT}`;
const ROUTES = ['/', '/certs', '/batches', '/round/1', '/tx/abc', '/tx/inspect'];
const THEMES = ['dark', 'light'];

const server = await preview({
  logLevel: 'error',
  preview: { host: '127.0.0.1', port: PORT, strictPort: true },
});
const browser = await chromium.launch({ headless: true });
let critical = 0;
let total = 0;

try {
  for (const theme of THEMES) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
    const page = await context.newPage();

    for (const route of ROUTES) {
      await page.goto(`${BASE}${route}`, { waitUntil: 'networkidle' });
      await page.evaluate((value) => {
        localStorage.setItem('ufc-explorer-theme', value);
      }, theme);
      await page.reload({ waitUntil: 'networkidle' });

      const results = await new AxeBuilder({ page }).analyze();
      const blocking = results.violations.filter((violation) => violation.impact === 'critical');
      total += results.violations.length;
      critical += blocking.length;

      const detail = blocking.map((violation) => `${violation.id}: ${violation.nodes.length}`).join(', ');
      console.log(
        `${theme} ${route}: ${results.violations.length} violations, ${blocking.length} critical${detail ? ` (${detail})` : ''}`,
      );
    }

    await context.close();
  }
} finally {
  await browser.close();
  await new Promise((resolve) => server.httpServer.close(resolve));
}

if (critical > 0) {
  console.error(`axe-core gate failed: ${critical} critical violations (${total} total)`);
  process.exit(1);
}

console.log(
  `axe-core gate passed: 0 critical violations in ${ROUTES.length * THEMES.length} audits (${total} total)`,
);
