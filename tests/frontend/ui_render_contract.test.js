import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const componentsDir = path.join(repoRoot, 'frontend/src/components');

function rustFiles(dir) {
  const files = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) files.push(...rustFiles(full));
    else if (entry.name.endsWith('.rs')) files.push(full);
  }
  return files;
}

test('class 属性不得把 {CONST} 当普通字符串输出', () => {
  const offenders = [];
  for (const file of rustFiles(componentsDir)) {
    const source = fs.readFileSync(file, 'utf8');
    const literal = /class="[^"]*\{[A-Z_]+\}/.exec(source);
    if (literal) {
      offenders.push(`${path.relative(repoRoot, file)}: ${literal[0].slice(0, 80)}`);
    }
  }
  assert.deepEqual(offenders, [], `这些 class 会把常量名渲染成字面量：\n${offenders.join('\n')}`);
});

test('view! 根节点不得使用裸 move || 闭包，避免闭包标记泄露成文本节点', () => {
  const offenders = [];
  for (const file of rustFiles(componentsDir)) {
    const source = fs.readFileSync(file, 'utf8');
    if (/view!\s*\{\s*\n\s*move\s*\|\|/.test(source)) {
      offenders.push(path.relative(repoRoot, file));
    }
  }
  assert.deepEqual(offenders, [], `这些组件的 view! 根节点需要包一层元素：${offenders.join(', ')}`);
});