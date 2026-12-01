// 编辑器正文载荷的格式判定。
//
// 正常格式是 Tiptap JSON；历史导入数据存的是 HTML。把判定抽成纯函数，
// 是为了让「JSON 解析失败时不要退化成空白」这条规则可以被 Node 测试直接覆盖，
// 而不用在测试里重抄一份实现。
export function decode_editor_content(payload) {
  const raw = payload === null || payload === undefined ? '' : String(payload);
  if (raw.trim() === '') {
    return { value: {}, isJson: true, isHtml: false };
  }
  try {
    return { value: JSON.parse(raw), isJson: true, isHtml: false };
  } catch (err) {
    // 只有明确以 '<' 开头的才按历史 HTML 处理。截断/损坏的 JSON 也可能
    // 含 '<'，若一律交给 HTML 解析器，会把原文里的一部分静默丢掉。
    const isHtml = raw.trimStart().startsWith('<');
    return { value: isHtml ? raw : {}, isJson: false, isHtml };
  }
}
