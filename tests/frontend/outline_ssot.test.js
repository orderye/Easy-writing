import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (rel) => fs.readFileSync(path.join(repoRoot, rel), 'utf8');

const outline = read('frontend/src/components/settings_panel/outline.rs');
const structure = read('frontend/src/components/structure_panel/mod.rs');
const polish = read('frontend/src/components/ai/polish_button.rs');

test('大纲不再为卷纲/章纲维护本地副本', () => {
  // 旧实现：每卷/每章一个 RwSignal 快照 + 挂载即写库。
  // 中央 chapters_map 更新后，keyed For 不重建子项，旧快照会覆盖新值。
  assert.ok(
    !outline.includes('RwSignal::new(vol.summary.clone())'),
    '卷纲仍在用本地 RwSignal 快照',
  );
  assert.ok(
    !outline.includes('RwSignal::new(ch.summary.clone())'),
    '章纲仍在用本地 RwSignal 快照',
  );
  assert.ok(
    outline.includes('app_ctx.volumes_list.get()') &&
      outline.includes('app_ctx.chapters_map.get()'),
    '大纲必须直接读取中央 volumes_list / chapters_map',
  );
});

test('大纲编辑章纲会同步 current_chapter，Structure 才能刷新', () => {
  assert.ok(
    outline.includes('app_ctx.current_chapter.set(Some(cur))'),
    '大纲修改当前章摘要后必须写回 current_chapter',
  );
  assert.ok(
    structure.includes('app_ctx.chapters_map.set(map)'),
    'Structure 修改章纲后必须写回 chapters_map',
  );
});

test('PolishButton 不再直接写只读 Signal，而是通过 on_adopt 回调', () => {
  assert.ok(polish.includes('on_adopt: Callback<String>'), '缺少 on_adopt 回调');
  assert.ok(polish.includes('on_adopt.run(new_text)'), '采纳后必须交给调用方写回');
  assert.ok(!polish.includes('content.set(new_text)'), '不得直接写只读 Signal');
});
