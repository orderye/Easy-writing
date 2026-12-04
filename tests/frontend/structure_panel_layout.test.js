import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (file) => fs.readFileSync(path.join(root, file), 'utf8');
const panel = read('frontend/src/components/structure_panel/mod.rs');
const volumes = read('frontend/src/components/structure_panel/volume_list.rs');
const save = read('frontend/src/components/structure_panel/save_button.rs');
const toggles = read('frontend/src/components/layout/panel_toggle.rs');

test('右栏使用语义表面与 44px 头部', () => {
  for (const source of [panel, volumes, save, toggles]) {
    assert.doesNotMatch(source, /bg-white|bg-slate-|dark:bg-slate-|text-slate-|border-slate-/);
  }
  assert.match(panel, /surface-panel/);
  assert.match(panel, /h-11 min-h-11/);
  assert.match(volumes, /h-9/);
});

test('保存按钮是图标入口，保留保存逻辑', () => {
  assert.match(save, /perform_save_async\(app_ctx\)\.await/);
  assert.match(save, /pending_editor_content/);
  assert.match(save, /save_chapter_content/);
  assert.match(save, /aria-label=title/);
  assert.match(save, /IconSave/);
  assert.doesNotMatch(save, /w-full py-2/);
  assert.match(panel, /<SaveButton app_ctx=app_ctx \/>/);
});

test('搜索与筛选紧凑且有无障碍标签', () => {
  for (const label of ['搜索章节标题', '清空搜索', '筛选状态：', '按视角角色筛选章节', '按故事时间筛选章节']) {
    assert.ok(panel.includes(`aria-label="${label}"`) || panel.includes(`aria-label=format!("${label}`));
  }
  assert.match(panel, /role="group" aria-label="按章节状态筛选"/);
  assert.match(panel, /grid grid-cols-2 gap-1\.5/);
});

test('当前章检查器默认折叠并保持元数据保存', () => {
  assert.match(panel, /inspector_open = RwSignal::new\(false\)/);
  assert.match(panel, /aria-expanded=move \|\| inspector_open\.get\(\)/);
  assert.match(panel, /aria-controls="current-chapter-inspector"/);
  assert.match(panel, /hidden=move \|\| !inspector_open\.get\(\)/);
  for (const label of ['当前章状态', '本章梗概摘要', '本章视角角色', '本章故事时间']) {
    assert.ok(panel.includes(`aria-label="${label}"`));
  }
  assert.match(panel, /save_chapter_meta/);
  assert.match(panel, /update_chapter_pov/);
});

test('虚拟化步进与固定行高一致并测量容器尺寸', () => {
  assert.match(volumes, /const ITEM_HEIGHT: f64 = 34\.0/);
  assert.equal((volumes.match(/h-\[34px\]/g) || []).length, 3);
  assert.doesNotMatch(volumes, /my-0\.5/);
  assert.match(volumes, /container_height\.set\(height\)/);
  assert.match(volumes, /client_height\(\) as f64/);
  assert.match(volumes, /st \/ ITEM_HEIGHT/);
  assert.match(volumes, /start_idx as f64 \* ITEM_HEIGHT/);
});

test('树保留切章、删除、拖拽与键盘和焦点语义', () => {
  for (const handler of ['request_switch_chapter', 'delete_chapter_by_id', 'create_chapter_in_volume', 'apply_chapter_drop', 'apply_volume_drop', 'delete_volume', 'on:dragstart', 'on:drop']) {
    assert.ok(volumes.includes(handler), `缺少 ${handler}`);
  }
  assert.match(volumes, /aria-selected=move \|\| is_active\(\)/);
  assert.match(volumes, /tabindex="0"/);
  assert.match(volumes, /on:keydown/);
  assert.match(volumes, /focus-visible:ring-2/);
  assert.match(volumes, /group-focus-within:opacity-100/);
  assert.match(volumes, /var\(--danger-color\)/);
});

test('左右开关暴露名称、展开状态与焦点样式', () => {
  assert.equal((toggles.match(/aria-expanded=move \|\| is_open\.get\(\)/g) || []).length, 2);
  assert.equal((toggles.match(/aria-label=move/g) || []).length, 2);
  assert.match(toggles, /hover:bg-\[var\(--surface-subtle\)\]/);
  assert.match(toggles, /focus-visible:ring-2/);
});
