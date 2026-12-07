import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

// 直接导入被测源码，而不是在测试里重抄判定逻辑。
const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const codecPath = path.join(repoRoot, 'js/src/content-codec.js');
const codec = await import(pathToFileURL(codecPath).href);

test('Tiptap JSON 被识别为 JSON 文档', () => {
  const payload = JSON.stringify({
    type: 'doc',
    content: [{ type: 'paragraph', content: [{ type: 'text', text: '正文' }] }],
  });
  const decoded = codec.decode_editor_content(payload);
  assert.equal(decoded.isJson, true);
  assert.equal(decoded.value.type, 'doc');
});

test('历史导入的 HTML 不会被当成空文档', () => {
  // 修复前：JSON.parse 失败后返回 false/空文档，用户看到空白编辑区。
  const decoded = codec.decode_editor_content('<p>休眠仓里的第一句话</p>');
  assert.equal(decoded.isJson, false);
  assert.equal(decoded.isHtml, true);
  assert.equal(decoded.value, '<p>休眠仓里的第一句话</p>');
});

test('损坏的 JSON 不会被当成 HTML 部分解析', () => {
  // 截断 JSON 里也可能出现 '<'，交给 HTML 解析器会丢掉一半原文。
  const decoded = codec.decode_editor_content(
    '{"type":"doc","content":[{"type":"text","text":"<危险>"}',
  );
  assert.equal(decoded.isJson, false);
  assert.equal(decoded.isHtml, false);
  assert.deepEqual(decoded.value, {});
});

test('空载荷等价于空文档，而不是 HTML', () => {
  for (const payload of ['', '   ', null, undefined]) {
    const decoded = codec.decode_editor_content(payload);
    assert.equal(decoded.isJson, true);
    assert.deepEqual(decoded.value, {});
  }
});

test('无法识别的正文不得被静默装载为空文档', () => {
  const bridge = fs.readFileSync(path.join(repoRoot, 'js/src/tiptap-bridge.js'), 'utf8');
  // 桥接必须把装载失败原因暴露给前端，前端据此告警并保留 pending 拦住保存。
  assert.ok(bridge.includes('export function get_content_load_error'), '缺少装载失败原因的出口');
  // set_content 必须先判定格式：无法识别时提前返回 false，
  // 且返回点在真正调用 setContent 之前（不触碰编辑器现有内容）。
  const guard = bridge.indexOf('!decoded.isJson && !decoded.isHtml');
  const apply = bridge.indexOf('activeEditor.commands.setContent(resolved');
  assert.ok(guard > -1 && apply > -1 && guard < apply, '无法识别的格式必须在装载前被拒绝');
  assert.ok(bridge.includes('Refusing to load unrecognized content format'));
  assert.ok(bridge.includes('contentLoadError = UNRECOGNIZED_CONTENT_ERROR'));
});

test('桥接实现只保留一份格式判定', () => {
  const bridge = fs.readFileSync(path.join(repoRoot, 'js/src/tiptap-bridge.js'), 'utf8');
  assert.ok(bridge.includes("from './content-codec.js'"), '桥接必须复用 content-codec');
  // 禁止再出现「解析失败就置空」的旧写法。
  assert.ok(!bridge.includes('fallback to empty'), '旧的空文档回退逻辑仍在');
});
