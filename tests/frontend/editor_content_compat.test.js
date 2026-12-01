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

test('桥接实现只保留一份格式判定', () => {
  const bridge = fs.readFileSync(path.join(repoRoot, 'js/src/tiptap-bridge.js'), 'utf8');
  assert.ok(bridge.includes("from './content-codec.js'"), '桥接必须复用 content-codec');
  // 禁止再出现「解析失败就置空」的旧写法。
  assert.ok(!bridge.includes('fallback to empty'), '旧的空文档回退逻辑仍在');
});
