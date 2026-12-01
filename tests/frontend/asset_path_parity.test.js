import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

// 资产路径规范化有两份实现：
// - js/src/asset-path.js（Tiptap 桥）
// - frontend/src/bridge/asset.rs 的 inline_js（WASM 桥/图库）
// 它们必须对同一组输入给出一致结果。共享 fixture 是唯一契约来源。
const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const fixture = JSON.parse(
  fs.readFileSync(path.join(repoRoot, 'tests/fixtures/asset_paths.json'), 'utf8'),
);

const assetPathSrc = fs.readFileSync(path.join(repoRoot, 'js/src/asset-path.js'), 'utf8');
const assetPathModule = await import(
  pathToFileURL(path.join(repoRoot, 'js/src/asset-path.js')).href
);

const rustBridgeSrc = fs.readFileSync(
  path.join(repoRoot, 'frontend/src/bridge/asset.rs'),
  'utf8',
);
const blocks = [...rustBridgeSrc.matchAll(/inline_js\s*=\s*r#"([\s\S]*?)"#/g)].map((m) => m[1]);
assert.ok(blocks.length > 0, 'asset.rs 中找不到 inline_js');
const tmp = path.join(os.tmpdir(), `ew-asset-parity-${process.pid}.mjs`);
fs.writeFileSync(tmp, blocks.join('\n'));
const rustBridge = await import(pathToFileURL(tmp).href);

test('Tiptap 资产路径实现与共享 fixture 一致', () => {
  assert.ok(assetPathSrc.includes('canonicalize_asset_src'));
  for (const { input, expected } of fixture) {
    assert.equal(assetPathModule.canonicalize_asset_src(input), expected, `input=${input}`);
  }
});

test('WASM 桥资产路径实现与共享 fixture 一致', () => {
  assert.equal(typeof rustBridge.canonicalize_asset_src, 'function');
  for (const { input, expected } of fixture) {
    assert.equal(rustBridge.canonicalize_asset_src(input), expected, `input=${input}`);
  }
});
