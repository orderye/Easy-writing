import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (rel) => fs.readFileSync(path.join(repoRoot, rel), 'utf8');

const workspace = read('frontend/src/workspace.rs');
const saveButton = read('frontend/src/components/structure_panel/save_button.rs');
const outline = read('frontend/src/components/settings_panel/outline.rs');
const chapterList = read('frontend/src/components/structure_panel/chapter_list.rs');
const revision = read('frontend/src/components/editor/revision_modal.rs');
const editorWrapper = read('frontend/src/components/editor/editor_wrapper.rs');

test('工作区加载失败不会被当成空作品而自动建卷建章', () => {
  // 旧实现：list_volumes(...).await.unwrap_or_default()，瞬时失败 → 空数组
  // → ensure_content 自动创建「第一卷/第一章」，数据库凭空多出内容。
  assert.ok(
    !workspace.includes('.send::<Vec<Volume>>()\n        .await\n        .unwrap_or_default()'),
    'list_volumes 仍用 unwrap_or_default 吞掉读取失败',
  );
  assert.ok(
    !workspace.includes('.send::<Vec<ChapterHeader>>()\n        .await\n        .unwrap_or_default()'),
    'list_chapter_headers 仍用 unwrap_or_default 吞掉读取失败',
  );
  assert.ok(
    workspace.includes('读取卷列表失败') && workspace.includes('读取章节列表失败'),
    '加载失败必须显式提示并停止，而不是继续自动建内容',
  );
  assert.ok(
    workspace.includes('clear_workspace(app_ctx)'),
    '切换作品后加载失败必须清空旧作品工作区，避免「新标题 + 旧正文」',
  );
  assert.ok(
    workspace.includes('crate::bridge::tiptap::get_word_count()'),
    '旧 HTML 章节装载后必须用编辑器重算字数，不能用 DB 里的旧口径',
  );
});

test('保存前必须有编辑器挂载与空文档双重保护', () => {
  assert.ok(
    saveButton.includes('is_editor_mounted'),
    '保存前必须检查编辑器是否挂载，否则 get_content_* 返回空会把整章覆盖',
  );
  assert.ok(
    saveButton.includes('已阻止保存以免覆盖正文') ||
      saveButton.includes('已阻止本次保存以免清空章节'),
    '阻止保存时必须给用户可见提示',
  );
  assert.ok(
    saveButton.includes('chapters_map'),
    '保存后必须同步章节列表字数，否则侧栏一直显示旧值',
  );
  assert.ok(
    saveButton.includes('pending_editor_content'),
    'set_content 失败尚未回放时必须阻止保存，否则会把上一章写进当前章',
  );
});

test('所有切章入口都走统一的 request_switch_chapter', () => {
  assert.ok(
    outline.includes('request_switch_chapter'),
    '大纲跳章必须复用统一切章通道（含未保存拦截与 current_volume 同步）',
  );
  assert.ok(
    !outline.includes('.send::<Option<Chapter>>()'),
    '大纲页仍在自行 get_chapter，绕过切章保护',
  );
  assert.ok(
    chapterList.includes('current_volume.set'),
    '切章后必须同步当前卷',
  );
  assert.ok(
    revision.includes('pending_editor_content'),
    '历史版本回退在编辑器未挂载时必须记 pending，避免空白编辑区',
  );
});

test('正文装载失败时保留 pending 并显式告警，不放行空文档覆盖', () => {
  // 挂载/回放是最后的防线：旧实现回放时无条件清 pending、吞掉失败返回值，
  // 损坏正文会被装成空文档再被一次普通保存覆盖掉。
  assert.ok(editorWrapper.includes('content_load_error'), '挂载装载失败必须读取降级原因并告警');
  assert.ok(
    editorWrapper.includes('if tiptap::set_content(&pending)'),
    'pending 回放必须检查返回值，失败时保留 pending 拦住保存',
  );
  assert.ok(
    workspace.includes('content_load_error') && chapterList.includes('content_load_error'),
    '初始加载与切章失败必须显式告警，不能只在控制台留痕',
  );
});

test('程序化改正文统一走 mark_editor_dirty', () => {
  const appShell = read('frontend/src/components/layout/app_shell.rs');
  // 只置 dirty、不增 edit_seq 会让保存误判为 Saved，丢掉保存期间的新输入。
  assert.ok(appShell.includes('mark_editor_dirty()'), '冲突插入等程序化修改必须走统一入口');
  assert.ok(
    !appShell.includes('save_status.set("dirty"'),
    '不应再手写「只置 dirty」的分叉逻辑',
  );
});
