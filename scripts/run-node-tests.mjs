#!/usr/bin/env node
/**
 * 目录级 Node 测试 runner。
 *
 * `node --test <dir>` 在不同 Node 版本上行为不一致：Node 20 支持目录，
 * Node 22 会把目录当模块解析而报 MODULE_NOT_FOUND。这里显式列出目录下的
 * `*.test.js` 再交给 `node --test`，保证 20/22/24 一致，也保留「新增测试文件
 * 自动发现」的能力。
 */
import { readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';

const dir = process.argv[2];
if (!dir) {
  console.error('用法: node scripts/run-node-tests.mjs <测试目录>');
  process.exit(2);
}

const files = readdirSync(dir)
  .filter((name) => name.endsWith('.test.js'))
  .sort()
  .map((name) => join(dir, name));

if (files.length === 0) {
  console.error(`测试目录 ${dir} 下没有 *.test.js`);
  process.exit(1);
}

const result = spawnSync(process.execPath, ['--test', ...files], {
  stdio: 'inherit',
});
process.exit(result.status ?? 1);
