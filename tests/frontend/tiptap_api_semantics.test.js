import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const src = fs.readFileSync(path.join(repoRoot, 'js/src/tiptap-bridge.js'), 'utf8');

test('insert_at_cursor 明确折叠选区，避免意外替换', () => {
  assert.ok(src.includes('setTextSelection(to)'), 'insert_at_cursor 应先把光标移到选区末尾');
  assert.ok(src.includes('insertContent(text)'), 'insert_at_cursor 应插入文本');
});

test('replace_selection 明确删除选区后再插入', () => {
  assert.ok(src.includes('deleteSelection()'), 'replace_selection 应显式删除选区');
  assert.ok(src.includes('insertContent(text)'), 'replace_selection 应插入替换文本');
});

test('两个 API 不再是同一实现', () => {
  const insertBlock = src.slice(src.indexOf('export function insert_at_cursor'), src.indexOf('export function replace_selection'));
  const replaceBlock = src.slice(src.indexOf('export function replace_selection'), src.indexOf('export function get_selection_text'));
  assert.notEqual(insertBlock.trim(), replaceBlock.trim());
});
