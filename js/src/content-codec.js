// 编辑器正文载荷的格式判定。
//
// 正常格式是 Tiptap JSON；历史导入数据存的是 HTML。把判定抽成纯函数，
// 是为了让「JSON 解析失败时不要退化成空白」这条规则可以被 Node 测试直接覆盖，
// 而不用在测试里重抄一份实现。
export function decode_editor_content(payload) {
  const raw = payload === null || payload === undefined ? '' : String(payload);
  if (raw.trim() === '') {
    return { value: {}, isJson: true };
  }
  try {
    return { value: JSON.parse(raw), isJson: true };
  } catch (err) {
    // 不是 JSON：按历史 HTML 处理，交给 Tiptap 解析。
    return { value: raw, isJson: false };
  }
}
