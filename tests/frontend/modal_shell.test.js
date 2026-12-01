import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const modalSrc = fs.readFileSync(
  path.join(repoRoot, 'frontend/src/components/common/modal.rs'),
  'utf8',
);

test('公共 ModalShell 统一 Escape / 遮罩 / 无障碍语义', () => {
  assert.ok(modalSrc.includes('ev::keydown'), '缺少 Escape 监听');
  assert.ok(modalSrc.includes('ev.key() == "Escape"'), 'Escape 未关闭弹层');
  assert.ok(modalSrc.includes('role="dialog"'), '缺少 role=dialog');
  assert.ok(modalSrc.includes('aria-modal="true"'), '缺少 aria-modal');
  assert.ok(modalSrc.includes('close_on_backdrop'), '缺少遮罩关闭开关');
  assert.ok(modalSrc.includes('stop_propagation'), '点卡片应阻止冒泡到遮罩');
});

test('业务弹层不再各自写 fixed inset-0 根节点', () => {
  const offenders = [];
  const walk = (dir) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, entry.name);
      if (entry.isDirectory()) walk(p);
      else if (entry.name.endsWith('.rs') && !p.endsWith('common/modal.rs')) {
        const text = fs.readFileSync(p, 'utf8');
        if (text.includes('fixed inset-0')) offenders.push(path.relative(repoRoot, p));
      }
    }
  };
  walk(path.join(repoRoot, 'frontend/src/components'));
  assert.deepEqual(offenders, [], `这些弹层仍在手写遮罩根节点：${offenders.join(', ')}`);
});

test('主要弹层都通过 ModalShell 挂载', () => {
  const files = [
    'frontend/src/components/ai/conflict_modal.rs',
    'frontend/src/components/ai/extraction_modal.rs',
    'frontend/src/components/ai/polish_modal.rs',
    'frontend/src/components/config/config_modal.rs',
    'frontend/src/components/config/update_modal.rs',
    'frontend/src/components/editor/revision_modal.rs',
    'frontend/src/components/export/export_modal.rs',
    'frontend/src/components/novel/import_modal.rs',
    'frontend/src/components/search/search_modal.rs',
    'frontend/src/components/settings_panel/trash_modal.rs',
  ];
  for (const rel of files) {
    assert.ok(
      fs.readFileSync(path.join(repoRoot, rel), 'utf8').includes('<ModalShell'),
      `${rel} 未使用 ModalShell`,
    );
  }
});
