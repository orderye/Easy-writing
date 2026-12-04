/**
 * 文档链接护栏脚本的测试。
 *
 * `scripts/check-docs-links.mjs` 挡的是「链接受损但没有任何报错」这类无声
 * 事故：绝对 file:// 链接在作者机器上可点开，换机器/CI 就全部失效。
 * 门禁本身必须被测，否则它失效时和不存在没有区别。
 *
 * 全部用例在临时目录造文件树并真实执行脚本。
 *
 * 运行：node --test tests/scripts/check_docs_links.test.js
 */

import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const SCRIPT = join(ROOT, 'scripts', 'check-docs-links.mjs');

/**
 * @param {object} options
 * @param {Record<string,string>} options.files 相对路径 → 文件内容
 */
function fixture({ files }) {
  const dir = mkdtempSync(join(tmpdir(), 'ew-doclinks-'));
  mkdirSync(join(dir, 'scripts'), { recursive: true });
  copyFileSync(SCRIPT, join(dir, 'scripts', 'check-docs-links.mjs'));
  for (const [rel, content] of Object.entries(files)) {
    const path = join(dir, rel);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, content);
  }
  return dir;
}

function run(dir) {
  const res = spawnSync(process.execPath, [join(dir, 'scripts', 'check-docs-links.mjs')], {
    cwd: dir,
    encoding: 'utf8',
  });
  return { code: res.status, out: `${res.stdout ?? ''}${res.stderr ?? ''}` };
}

test('相对链接指向存在的文件时通过', () => {
  const dir = fixture({
    files: {
      'README.md': '# 根\n\n见 [指南](Docs/guide.md) 与 [外部](https://example.com) 与 [锚点](#top)。\n',
      'Docs/guide.md': '# 指南\n\n回到 [首页](../README.md)。\n',
    },
  });
  try {
    const { code, out } = run(dir);
    assert.equal(code, 0, `应当通过，输出：${out}`);
    assert.match(out, /文档链接护栏通过/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('绝对 file:// 链接必须失败', () => {
  const dir = fixture({
    files: {
      'Docs/a.md': '[坏链](file:///Volumes/WD%20Drive/%E9%A1%B9%E7%9B%AE/repo/Docs/b.md)\n',
      'Docs/b.md': '# b\n',
    },
  });
  try {
    const { code, out } = run(dir);
    assert.equal(code, 1, `file:// 必须被拒，输出：${out}`);
    assert.match(out, /绝对 file:\/\//);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('指向仓库外的绝对路径必须失败', () => {
  const dir = fixture({
    files: { 'Docs/a.md': '[坏链](/Users/someone/notes.md)\n' },
  });
  try {
    const { code, out } = run(dir);
    assert.equal(code, 1, `绝对路径必须被拒，输出：${out}`);
    assert.match(out, /仓库外的绝对路径/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('相对链接指向不存在的文件时失败', () => {
  const dir = fixture({
    files: { 'Docs/a.md': '[坏链](./missing.md)\n' },
  });
  try {
    const { code, out } = run(dir);
    assert.equal(code, 1, `失效链接必须被拒，输出：${out}`);
    assert.match(out, /不存在/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('带锚点与 %20 编码的相对链接可正常解析', () => {
  const dir = fixture({
    files: {
      'Docs/a.md': '[源码](../src/main.rs#L10) 与 [空格文件名](./%E6%96%87%20%E6%A1%A3.md)\n',
      'src/main.rs': 'fn main() {}\n',
      'Docs/文 档.md': '# 文档\n',
    },
  });
  try {
    const { code, out } = run(dir);
    assert.equal(code, 0, `锚点/编码链接应当通过，输出：${out}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('.cnb-worktree 副本不参与检查', () => {
  // 该目录是 CNB 的独立 worktree，内容与本仓库重复；
  // 若把它算进来，同一份链接会被检查两遍，修复时也容易改错副本。
  const dir = fixture({
    files: {
      'Docs/a.md': '# a\n',
      '.cnb-worktree/Docs/broken.md': '[坏链](file:///tmp/x.md)\n',
    },
  });
  try {
    const { code, out } = run(dir);
    assert.equal(code, 0, `worktree 副本应被忽略，输出：${out}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});