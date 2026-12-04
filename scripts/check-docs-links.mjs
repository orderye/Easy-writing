#!/usr/bin/env node
/**
 * 文档链接护栏：仓库内的 Markdown 必须使用可移植的相对链接。
 *
 * 背景：Docs/ 下的文档曾用 `file:///Volumes/.../Docs/xxx.md` 这样的绝对
 * 本机路径互相引用。这类链接在作者机器上能点开，换一台机器（或 CI）就
 * 全部失效 —— 而失效是无声的：Markdown 渲染成普通文字，没有任何报错。
 * 57 处这样的链接长期存在于 10 份文档里，没有一个人会逐条点开检查。
 *
 * 本脚本把「链接可用」固化为可执行检查：
 *   1. 禁止 `file://` 链接（必须写成相对仓库根或相对当前文件的路径）；
 *   2. 禁止指向仓库外的绝对文件路径（`/Users/...`、`/Volumes/...`）；
 *   3. 相对链接必须解析到真实存在的文件（锚点、http(s)、mailto 除外）。
 *
 * 用法：node scripts/check-docs-links.mjs
 * Exit 0 = 通过；Exit 1 = 有失效链接。
 */

import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join, relative, resolve } from 'node:path';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const SKIP_DIRS = new Set(['node_modules', '.git', 'target', '.cnb-worktree']);

/** 收集需要检查的 Markdown：仓库根 `*.md` + `Docs/**`。 */
function markdownFiles() {
  const files = [];
  for (const name of readdirSync(ROOT)) {
    if (name.endsWith('.md')) files.push(join(ROOT, name));
  }
  const walk = (dir) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      if (SKIP_DIRS.has(entry.name)) continue;
      const path = join(dir, entry.name);
      if (entry.isDirectory()) walk(path);
      else if (entry.name.endsWith('.md')) files.push(path);
    }
  };
  const docs = join(ROOT, 'Docs');
  if (existsSync(docs)) walk(docs);
  return files.sort();
}

/**
 * 提取 Markdown 链接目标。
 * 支持 `[text](dest)`、`![alt](dest)`、`<dest>` 包裹与可选 title。
 */
function linkTargets(markdown) {
  const targets = [];
  const re = /!?\[[^\]]*\]\(\s*(<[^>]*>|[^)\s]+)(?:\s+(?:"[^"]*"|'[^']*'))?\s*\)/g;
  for (const m of markdown.matchAll(re)) {
    targets.push(m[1].replace(/^<|>$/g, ''));
  }
  return targets;
}

function isExternal(target) {
  return /^(https?:|mailto:|tel:|#)/i.test(target);
}

/** 去掉锚点与查询串，再解码 `%20` 一类转义。 */
function toPathPart(target) {
  const withoutFragment = target.split('#')[0].split('?')[0];
  try {
    return decodeURIComponent(withoutFragment);
  } catch {
    return withoutFragment;
  }
}

const errors = [];
const files = markdownFiles();
let checkedLinks = 0;

for (const file of files) {
  const rel = relative(ROOT, file).replace(/\\/g, '/');
  const markdown = readFileSync(file, 'utf8');
  for (const target of linkTargets(markdown)) {
    checkedLinks += 1;

    if (target.startsWith('file://')) {
      errors.push(`${rel}: 绝对 file:// 链接不可移植 —— ${target}`);
      continue;
    }
    if (target.startsWith('/')) {
      errors.push(`${rel}: 指向仓库外的绝对路径 —— ${target}`);
      continue;
    }
    if (isExternal(target)) continue;

    const part = toPathPart(target);
    if (!part) continue;

    const resolved = resolve(dirname(file), part);
    if (!existsSync(resolved)) {
      errors.push(`${rel}: 相对链接指向不存在的路径 —— ${target}`);
    }
  }
}

console.log(`检查 ${files.length} 份 Markdown，共 ${checkedLinks} 个链接。`);

if (errors.length > 0) {
  for (const e of errors) console.error(`❌ ${e}`);
  console.error(`\n文档链接护栏未通过（${errors.length} 个失效链接）。`);
  process.exit(1);
}

console.log('文档链接护栏通过（全部为可移植的相对链接）。');
process.exit(0);