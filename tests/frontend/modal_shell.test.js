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
  assert.ok(modalSrc.includes('tabindex="-1"'), 'dialog 必须可编程聚焦');
  assert.ok(modalSrc.includes('#[prop(optional)] aria_label: Option<String>'));
  assert.ok(modalSrc.includes('#[prop(optional)] aria_labelledby: Option<String>'));
});

test('键盘关闭与遮罩关闭受同一开关控制且只处理栈顶', () => {
  assert.match(
    modalSrc,
    /if ev\.key\(\) == "Escape" \{\s*if close_on_backdrop\.get_untracked\(\) \{/,
    'Esc 必须遵循 close_on_backdrop',
  );
  assert.match(
    modalSrc,
    /if !is_top_modal\(modal_id\) \{\s*return;\s*\}/,
    '非栈顶弹窗不得响应键盘或遮罩关闭',
  );
  assert.match(
    modalSrc,
    /let backdrop_close = move \|\| \{\s*if is_top_modal\(modal_id\) && close_on_backdrop\.get_untracked\(\)/,
    '遮罩必须复用栈顶与关闭开关判断',
  );
});

test('初始聚焦优先 data-autofocus，其次首个可聚焦元素，最后 dialog', () => {
  assert.match(modalSrc, /query_selector\("\[data-autofocus\]"\)/);
  assert.match(modalSrc, /if let Some\(element\) = autofocus[\s\S]*else if let Some\(element\) = focusable_elements\(&dialog\)\.into_iter\(\)\.next\(\)/);
  assert.match(modalSrc, /let _ = dialog\.focus\(\);/);
});

test('Tab 与 Shift+Tab 圈定焦点且跳过不可用元素', () => {
  assert.match(modalSrc, /if ev\.key\(\) != "Tab"/);
  assert.match(modalSrc, /ev\.shift_key\(\)/);
  assert.match(modalSrc, /let wraps_forward = ev\.shift_key\(\)/);
  assert.match(modalSrc, /let wraps_backward = !ev\.shift_key\(\)/);
  assert.match(modalSrc, /if wraps_forward \|\| wraps_backward \|\| outside/);
  assert.match(modalSrc, /if element\.tab_index\(\) >= 0/);
  assert.match(modalSrc, /has_attribute\("hidden"\)/);
  assert.match(modalSrc, /rect\.width\(\) > 0\.0 && rect\.height\(\) > 0\.0/);
  assert.match(modalSrc, /&"disabled"\.into\(\)/);
});

test('卸载时按后进先出恢复打开前焦点', () => {
  assert.match(modalSrc, /let previous_focus = document\(\)\s*\.active_element\(\)/);
  assert.match(modalSrc, /let was_top = MODAL_STACK\.with/);
  assert.match(modalSrc, /stack\.retain\(\|id\| \*id != modal_id\)/);
  assert.match(modalSrc, /previous_focus\.filter\(\|element\| element\.is_connected\(\)\)/);
});

test('业务弹层不再各自写 fixed inset-0 根节点', () => {
  const offenders = [];
  const walk = (dir) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, entry.name);
      if (entry.isDirectory()) walk(p);
      else if (entry.name.endsWith('.rs') && !p.split(path.sep).join('/').endsWith('common/modal.rs')) {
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
