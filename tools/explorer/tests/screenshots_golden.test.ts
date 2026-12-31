import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

const manifest = JSON.parse(
  readFileSync(join(process.cwd(), 'tests/golden/screenshots.json'), 'utf8'),
);
const FRAMES = [
  'tx-inspect-dark.png',
  'tx-inspect-result-dark.png',
  'tx-inspect-light.png',
  'tx-inspect-result-light.png',
];
const SHA256 = /^[0-9a-f]{64}$/;

function expectGolden(platform: string): void {
  const hashes = manifest.platforms[platform];
  expect(hashes, `platforms.${platform}`).toBeDefined();
  expect(Object.keys(hashes).sort()).toEqual([...FRAMES].sort());
  for (const name of FRAMES) {
    expect(hashes[name], `${platform}/${name}`).toMatch(SHA256);
  }
  expect(new Set(FRAMES.map((name) => hashes[name])).size).toBe(FRAMES.length);
}

describe('web screenshot golden manifest (UFC-182, BF-13)', () => {
  it('pins the canonical linux runner', () => {
    expect(manifest.version).toBe(1);
    expect(manifest.canonical_os).toBe('linux');
    expect(manifest.runner_image).toBe('ubuntu-26.04');
    expect(manifest.algorithm).toBe('sha256-png');
    expect(manifest.width).toBe(1280);
    expect(manifest.height).toBe(900);
  });

  it('has linux pixel hashes for all /tx/inspect frames (strict CI gate)', () => {
    expectGolden('linux');
  });

  it('keeps win32 as a secondary platform', () => {
    expectGolden('win32');
  });
});
