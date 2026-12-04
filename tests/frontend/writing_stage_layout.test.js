import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (rel) => fs.readFileSync(path.join(rootDir, rel), 'utf8');
const files = [
  'frontend/src/components/layout/writing_stage.rs',
  'frontend/src/components/editor/editor_wrapper.rs',
  'frontend/src/components/editor/toolbar.rs',
  'frontend/src/components/editor/chapter_nav.rs',
  'frontend/src/components/editor/status_bar.rs',
  'frontend/src/components/editor/bubble_menu.rs',
];
const sources = Object.fromEntries(files.map((file) => [file, read(file)]));
const all = Object.values(sources).join('\n');

test('中央写作路径不写死白色或 slate 表面，并使用主题令牌', () => {
  assert.doesNotMatch(all, /bg-white|bg-slate-|dark:bg-slate-/);
  assert.doesNotMatch(all, /border-slate-|text-slate-/);
  for (const surface of ['surface-panel', 'surface-raised', 'paper-surface']) {
    assert.ok(all.includes(surface), `缺少 ${surface}`);
  }
  for (const token of ['--text-primary', '--text-secondary', '--text-muted', '--border-color', '--accent-color']) {
    assert.ok(all.includes(`var(${token})`), `缺少 ${token}`);
  }
  assert.match(sources[files[1]], /paper-surface/);
  assert.match(sources[files[0]], /bg-\[var\(--app-bg\)\]/);
});

test('章节导航保持 44px、简化面包屑并分组章节与操作', () => {
  const nav = sources[files[3]];
  assert.match(nav, /h-11/);
  assert.match(nav, /aria-label="章节位置"/);
  assert.match(nav, /aria-label="章节切换"/);
  assert.match(nav, /aria-label="章节操作"/);
  assert.doesNotMatch(nav, /当前位置/);
  assert.doesNotMatch(nav, /w-px/);
  assert.match(nav, /min-w-0/);
  assert.match(nav, /truncate/);
  assert.match(nav, /更多章节操作/);
  assert.match(nav, /aria-expanded/);
});

test('工具栏 40px、分组留白、可滚动且不挤压正文', () => {
  const toolbar = sources[files[2]];
  assert.match(toolbar, /h-10/);
  assert.match(toolbar, /shrink-0 overflow-x-auto/);
  assert.doesNotMatch(toolbar, /w-px/);
  assert.match(toolbar, /role="toolbar"/);
  assert.match(toolbar, /aria-pressed/);
  assert.match(toolbar, /aria-label="一级标题"/);
  assert.match(toolbar, /aria-label="插入图片"/);
});

test('正文纸面限宽约 800px，并提供加载语义', () => {
  const editor = sources[files[1]];
  assert.match(editor, /max-w-\[800px\]/);
  assert.match(editor, /aria-busy/);
  assert.match(editor, /正在准备编辑器/);
  assert.doesNotMatch(editor, /mount_editor\([\s\S]*mount_editor\(/);
});

test('状态栏 30px、异常截断且模式按钮暴露状态', () => {
  const status = sources[files[4]];
  assert.match(status, /h-\[30px\]/);
  assert.match(status, /overflow-hidden/);
  assert.match(status, /save_alert[\s\S]*truncate/);
  assert.match(status, /aria-pressed=move \|\| app_ctx\.is_ghost_completion_enabled\.get\(\)/);
  assert.match(status, /aria-pressed=move \|\| app_ctx\.is_focus_mode\.get\(\)/);
  assert.match(status, /title=title/);
});

test('选区气泡支持键盘 click、标签和视口碰撞翻转', () => {
  const bubble = sources[files[5]];
  assert.match(bubble, /aria-label="选中文字 AI 操作"/);
  assert.match(bubble, /aria-label="润色选中文字"/);
  assert.match(bubble, /on:mousedown=move \|ev\| ev\.prevent_default\(\)/);
  assert.match(bubble, /on:click=move \|_\| run_action/);
  assert.match(bubble, /c\.bottom/);
  assert.match(bubble, /c\.top - BUBBLE_HEIGHT - BUBBLE_GAP/);
  assert.match(bubble, /viewport_width - width - BUBBLE_MARGIN/);
  assert.match(bubble, /viewport_height - height - BUBBLE_MARGIN/);
  assert.match(bubble, /node_ref=menu_ref/);
  assert.match(bubble, /menu\.offset_width\(\)/);
  assert.match(bubble, /menu\.offset_height\(\)/);
});

test('保留单实例、保存、切章和 AI 业务入口', () => {
  assert.match(sources[files[1]], /tiptap::mount_editor\(\s*"tiptap-editor-root"/);
  assert.match(sources[files[1]], /app_ctx\.mark_editor_dirty\(\)/);
  assert.match(sources[files[3]], /request_switch_chapter/);
  assert.match(sources[files[3]], /perform_save/);
  assert.match(sources[files[3]], /trigger_chapter_extract/);
  assert.match(sources[files[5]], /invoke_cmd\("ai_polish"\)/);
  assert.match(sources[files[5]], /tiptap::replace_selection/);
  assert.match(sources[files[5]], /app_ctx\.mark_editor_dirty\(\)/);
});
