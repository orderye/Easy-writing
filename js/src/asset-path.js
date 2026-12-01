// 正文图片 src 的规范化。
//
// 这是 Tiptap 桥与前端图库共用的唯一 JS 实现；与
// frontend/src/bridge/asset.rs 的 inline_js 通过同一份
// tests/fixtures/asset_paths.json 校验，避免两边越界规则再次分叉。
export function canonicalize_asset_src(src) {
  if (!src) return '';
  if (/^(data:|blob:)/i.test(src)) return src;
  if (/^(https?:)/i.test(src) && !src.includes('asset.localhost')) return src;

  let rel = src;
  if (rel.startsWith('asset://local/')) {
    rel = rel.slice('asset://local/'.length);
  }
  try {
    rel = decodeURIComponent(rel);
  } catch (e) {}
  const idx = rel.indexOf('images/');
  if (idx === -1) return src;

  const segments = [];
  for (const seg of rel.slice(idx + 'images/'.length).split('/')) {
    if (!seg || seg === '.') continue;
    if (seg === '..') {
      if (segments.length === 0) return '';
      segments.pop();
    } else {
      segments.push(seg);
    }
  }
  return 'asset://local/images/' + segments.join('/');
}
