#!/usr/bin/env node
/**
 * 代码量预算脚本（代码减半计划 Phase 0）。
 *
 * 口径与 `Docs/代码减半计划.md` §一 一致：
 *   - 源码 = src-tauri/src + frontend/src + shared-types/src + js/src + scripts
 *   - 测试 = src-tauri/tests + tests/frontend + tests/scripts
 *   - 生成物 = frontend/public（单独统计，不计入预算）
 *   - Docs 单独统计，不计入代码总量
 *
 * 默认只报告，不阻断；`--check` 才会在超预算时 exit 1。
 *
 * 用法：
 *   node scripts/count-lines.mjs
 *   node scripts/count-lines.mjs --check
 *   node scripts/count-lines.mjs --json
 */

import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join, relative, extname } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const json = args.includes('--json');
const check = args.includes('--check');

const SOURCE_EXT = new Set(['.rs', '.js', '.mjs', '.css', '.html']);
const TEST_EXT = new Set(['.rs', '.js', '.mjs']);
const DOC_EXT = new Set(['.md']);

/** 不参与统计的目录（构建产物、依赖、历史 worktree）。 */
const SKIP_DIRS = new Set([
  'node_modules',
  'target',
  '.git',
  '.cnb-worktree',
  'release-packages',
  'dist',
]);

/**
 * 分组定义：每组一个或多个根目录，外加预算。
 * 预算来自《代码减半计划》§三「安全线」目标；未达标前只告警。
 */
const GROUPS = [
  { key: 'backend-src', label: '后端源码', roots: ['src-tauri/src'], ext: SOURCE_EXT, budget: 18000 },
  { key: 'frontend-src', label: '前端源码', roots: ['frontend/src'], ext: SOURCE_EXT, budget: 12600 },
  { key: 'shared-types', label: '共享类型', roots: ['shared-types/src'], ext: SOURCE_EXT, budget: 1300 },
  { key: 'js-bridge', label: 'JS 桥', roots: ['js/src'], ext: SOURCE_EXT, budget: 1300 },
  { key: 'scripts', label: '脚本', roots: ['scripts'], ext: new Set(['.js', '.mjs']), budget: 700 },
  { key: 'tests-backend', label: '后端测试', roots: ['src-tauri/tests'], ext: TEST_EXT, budget: 10500 },
  { key: 'tests-frontend', label: '前端测试', roots: ['tests/frontend'], ext: TEST_EXT, budget: 1600 },
  { key: 'tests-scripts', label: '脚本测试', roots: ['tests/scripts'], ext: TEST_EXT, budget: 450 },
  {
    key: 'generated',
    label: '生成物（不入预算）',
    roots: ['frontend/public'],
    ext: new Set(['.js', '.css', '.html']),
    budget: null,
  },
  { key: 'docs', label: '文档（不入预算）', roots: ['Docs'], ext: DOC_EXT, budget: null },
];

function countLines(file) {
  const text = readFileSync(file, 'utf8');
  if (!text) return 0;
  return text.split('\n').length - (text.endsWith('\n') ? 1 : 0);
}

function walk(root) {
  const out = [];
  const stack = [root];
  while (stack.length > 0) {
    const dir = stack.pop();
    let entries;
    try {
      entries = readdirSync(dir, { withFileTypes: true });
    } catch {
      continue;
    }
    for (const entry of entries) {
      if (entry.isDirectory()) {
        if (!SKIP_DIRS.has(entry.name)) stack.push(join(dir, entry.name));
        continue;
      }
      out.push(join(dir, entry.name));
    }
  }
  return out;
}

function measure(group) {
  let lines = 0;
  let files = 0;
  for (const root of group.roots) {
    const abs = join(ROOT, root);
    for (const file of walk(abs)) {
      if (!group.ext.has(extname(file))) continue;
      // 生成物组只统计构建产物，避免把源目录里的同名文件混进来。
      lines += countLines(file);
      files += 1;
    }
  }
  return { lines, files };
}

const results = GROUPS.map((group) => {
  const { lines, files } = measure(group);
  return { ...group, lines, files, delta: group.budget == null ? null : lines - group.budget };
});

const sourceKeys = new Set(['backend-src', 'frontend-src', 'shared-types', 'js-bridge', 'scripts']);
const testKeys = new Set(['tests-backend', 'tests-frontend', 'tests-scripts']);

const sum = (keys) =>
  results.filter((r) => keys.has(r.key)).reduce((acc, r) => acc + r.lines, 0);

const sourceLines = sum(sourceKeys);
const testLines = sum(testKeys);
const codeLines = sourceLines + testLines;
const sourceBudget = results
  .filter((r) => sourceKeys.has(r.key))
  .reduce((acc, r) => acc + (r.budget ?? 0), 0);
const testBudget = results
  .filter((r) => testKeys.has(r.key))
  .reduce((acc, r) => acc + (r.budget ?? 0), 0);

const report = {
  measuredAt: new Date().toISOString(),
  codeLines,
  halfTarget: Math.floor(codeLines / 2),
  source: { lines: sourceLines, budget: sourceBudget },
  tests: { lines: testLines, budget: testBudget },
  groups: results.map(({ key, label, lines, files, budget, delta }) => ({
    key,
    label,
    lines,
    files,
    budget,
    delta,
  })),
};

if (json) {
  console.log(JSON.stringify(report, null, 2));
} else {
  const pad = (s, n) => String(s).padEnd(n, ' ');
  const num = (n) => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  console.log('代码量基线（口径见 Docs/代码减半计划.md §一）\n');
  console.log(`${pad('分组', 20)}${pad('行数', 10)}${pad('文件', 8)}${pad('预算', 10)}状态`);
  console.log('-'.repeat(64));
  for (const r of results) {
    const status =
      r.budget == null
        ? '—'
        : r.delta > 0
          ? `超 ${num(r.delta)}`
          : r.delta === 0
            ? '达标'
            : `余 ${num(-r.delta)}`;
    console.log(
      `${pad(r.label, 20)}${pad(num(r.lines), 10)}${pad(num(r.files), 8)}${pad(r.budget == null ? '—' : num(r.budget), 10)}${status}`,
    );
  }
  console.log('-'.repeat(64));
  console.log(`源码合计：${num(sourceLines)}（预算 ${num(sourceBudget)}）`);
  console.log(`测试合计：${num(testLines)}（预算 ${num(testBudget)}）`);
  console.log(`代码合计（不含 Docs）：${num(codeLines)}`);
  console.log(`减半目标线：${num(Math.floor(codeLines / 2))}`);
  console.log(`\n说明：默认只告警，不阻断；加 --check 才会在超预算时 exit 1。`);
}

if (check) {
  const over = [];
  if (sourceLines > sourceBudget) over.push(`源码超预算 ${sourceLines - sourceBudget} 行`);
  if (testLines > testBudget) over.push(`测试超预算 ${testLines - testBudget} 行`);
  if (over.length > 0) {
    console.error(`\n预算检查失败：${over.join('；')}`);
    process.exit(1);
  }
}
