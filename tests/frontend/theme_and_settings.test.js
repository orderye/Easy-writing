import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (rel) => fs.readFileSync(path.join(repoRoot, rel), 'utf8');

const theme = read('frontend/src/theme.rs');
const pref = read('frontend/src/components/config/pref_tab.rs');
const retention = read('frontend/src/components/config/retention_panel.rs');
const palette = read('frontend/src/components/search/command_palette.rs');
const quick = read('frontend/src/components/layout/folio_topbar.rs');
const revision = read('frontend/src/components/editor/revision_modal.rs');

test('主题只有一个写入口，且 sepia 可从偏好页与快速切换到达', () => {
  assert.ok(theme.includes('pub fn apply_theme'), '缺少应用主题入口');
  assert.ok(theme.includes('pub fn set_theme'), '缺少应用并持久化入口');
  assert.ok(theme.includes('THEME_SEPIA'), '主题控制器缺少 sepia');
  assert.ok(theme.includes('THEME_OPTIONS'), '缺少主题选项表');
  assert.ok(pref.includes('THEME_OPTIONS'), '偏好页应遍历统一主题选项');
  assert.ok(pref.includes('sepia') || theme.includes('护眼米色'), '偏好页缺少护眼主题');
  assert.ok(palette.includes('crate::theme::set_theme'), '命令面板应复用 set_theme');
  assert.ok(quick.includes('crate::theme::cycle_theme'), '快速切换应复用 cycle_theme');
  // 不允许再手写 set_app_setting(THEME)
  for (const [name, src] of [
    ['pref_tab', pref],
    ['command_palette', palette],
    ['settings_panel', quick],
  ]) {
    assert.ok(
      !src.includes('set_app_setting') || !src.includes('keys::THEME'),
      `${name} 仍在手写主题持久化`,
    );
  }
});

test('设置保存失败必须显示失败，不能假装成功', () => {
  assert.ok(pref.includes('failures'), '偏好页缺少失败收集');
  assert.ok(pref.includes('偏好设置未保存'), '偏好页缺少失败提示');
  assert.ok(retention.includes('failures'), '保留策略缺少失败收集');
  assert.ok(retention.includes('保留策略未保存'), '保留策略缺少失败提示');
  assert.ok(
    !pref.includes('let _ = write_setting'),
    '偏好页仍有吞掉写入错误的调用',
  );
  assert.ok(
    !retention.includes('let _ = write_setting'),
    '保留策略仍有吞掉写入错误的调用',
  );
});

test('历史版本回退走统一切章通道', () => {
  assert.ok(revision.includes('do_switch_chapter'), '回退后应走统一切章通道');
  assert.ok(
    !revision.includes('tiptap::set_content'),
    '回退仍在手写编辑器装载，会绕过 current_volume/pending 保护',
  );
});
