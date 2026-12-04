import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const source = fs.readFileSync(path.join(repoRoot, 'frontend/src/components/settings_panel/mod.rs'), 'utf8');

test('设定面板使用语义表面且不写死浅深色背景', () => {
  assert.match(source, /surface-panel/);
  for (const token of [
    '--text-primary', '--text-secondary', '--text-muted', '--border-color',
    '--accent-color', '--accent-soft', '--surface-raised', '--surface-subtle',
  ]) {
    assert.ok(source.includes(`var(${token})`), `缺少语义变量 ${token}`);
  }
  assert.doesNotMatch(source, /bg-(?:white|slate-)/);
  assert.match(source, /max-w-full min-w-0/);
  assert.match(source, /min-w-0 w-full/);
  assert.match(source, /grid-cols-3 gap-1/);
});

test('六个设定 Tab 保留表驱动与 active_settings_tab 切换', () => {
  for (const [key, label] of [
    ['worldview', '设定'], ['character', '角色'], ['plot', '剧情'],
    ['foreshadow', '伏笔'], ['outline', '大纲'], ['lexicon', '词库'],
  ]) {
    assert.ok(source.includes(`("${key}", "${label}"`));
  }
  assert.match(source, /const TABS: \[\(&str, &str, &str\); 6\]/);
  assert.match(source, /active_settings_tab\.set\(key\.to_string\(\)\)/);
  for (const view of ['CharactersView', 'PlotLinesView', 'ForeshadowBoardView', 'OutlineView', 'LexiconView', 'WorldviewView']) {
    assert.ok(source.includes(`<${view} app_ctx=app_ctx />`));
  }
});

test('设定面板暴露标签、选中状态和当前内容关联', () => {
  for (const semantic of [
    'aria-label="设定面板"', 'role="tablist"', 'role="tab"', 'aria-selected=',
    'aria-controls="settings-panel-content"', 'role="tabpanel"', 'aria-labelledby=',
    'aria-label="作品名称"', 'aria-label="搜索设定、角色、剧情"',
    'aria-label="清空搜索"', 'aria-current=',
  ]) {
    assert.ok(source.includes(semantic), `缺少语义 ${semantic}`);
  }
});

test('底部工具保持可见并沿用原有状态与导出重置逻辑', () => {
  for (const handler of [
    'is_config_open.set(true)', 'is_setting_changes_modal_open.set(true)',
    'is_novel_manager_open.set(true)', 'is_trash_modal_open.set(true)',
    'is_import_modal_open.set(true)', 'is_export_modal_open.set(true)',
    'export_progress.set(None)', 'export_summary.set(None)', 'export_error.set(None)',
  ]) {
    assert.ok(source.includes(handler), `缺少原操作 ${handler}`);
  }
  assert.match(source, /crate::theme::cycle_theme\(app_ctx\)/);
  assert.match(source, /settings_search_query\.set\(event_target_value\(&ev\)\)/);
  assert.match(source, /settings_search_query\.set\(String::new\(\)\)/);
});
