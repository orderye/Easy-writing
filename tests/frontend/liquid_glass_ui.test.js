import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (rel) => fs.readFileSync(path.join(rootDir, rel), 'utf8');

test('Liquid Glass CSS 定义完整的 Apple 液态玻璃令牌与组件类', () => {
  const css = read('frontend/styles/main.css');
  for (const token of [
    '--lg-fill', '--lg-fill-hover', '--lg-tint-fill', '--lg-tint-hover',
    '--lg-border', '--lg-rim-outer', '--lg-highlight-top', '--lg-highlight-bottom',
    '--lg-specular', '--lg-shadow', '--lg-shadow-float', '--lg-track-bg',
    '--lg-lens-bg', '--lg-lens-shadow', '--lg-blur', '--lg-modal-blur',
  ]) {
    assert.ok(css.includes(`${token}:`), `缺少液态玻璃令牌 ${token}`);
  }
  for (const cls of [
    '.lg-btn', '.lg-btn-tinted', '.lg-btn-danger', '.lg-group', '.lg-group-item',
    '.lg-tabs', '.lg-tab', '.lg-input', '.lg-popover', '.lg-bubble',
    '.lg-modal', '.lg-card', '.lg-badge',
  ]) {
    assert.ok(css.includes(cls), `缺少液态玻璃组件类 ${cls}`);
  }
  assert.ok(css.includes('--lg-mx'), '缺少指针高光水平坐标变量');
  assert.ok(css.includes('--lg-my'), '缺少指针高光垂直坐标变量');
  assert.ok(css.includes('[data-lg-hover="true"]::after'), '缺少悬停折射高光层');
});

test('液态玻璃指针高光微引擎已打包并挂载到入口页', () => {
  const src = read('js/src/liquid-glass.js');
  const bundle = read('frontend/public/liquid-glass.bundle.js');
  const html = read('frontend/index.html');
  const pkg = read('package.json');

  assert.match(src, /requestAnimationFrame/);
  assert.match(src, /prefers-reduced-motion: reduce/);
  assert.match(src, /data-transparency/);
  assert.ok(bundle.length > 0, 'liquid-glass.bundle.js 为空');
  assert.match(html, /liquid-glass\.bundle\.js/);
  assert.match(pkg, /"build:glass"/);
});

test('核心工作台控件采用液态玻璃体系（Glass on controls, plain panels）', () => {
  const toolbar = read('frontend/src/components/editor/toolbar.rs');
  const nav = read('frontend/src/components/editor/chapter_nav.rs');
  const bubble = read('frontend/src/components/editor/bubble_menu.rs');
  const settings = read('frontend/src/components/settings_panel/mod.rs');
  const structure = read('frontend/src/components/structure_panel/mod.rs');
  const palette = read('frontend/src/components/search/command_palette.rs');
  const config = read('frontend/src/components/config/config_modal.rs');

  assert.match(toolbar, /lg-group/);
  assert.match(toolbar, /lg-group-item/);
  assert.match(nav, /lg-btn-tinted/);
  assert.match(nav, /lg-popover/);
  assert.match(bubble, /lg-bubble/);
  assert.match(settings, /lg-tabs/);
  assert.match(settings, /lg-input/);
  assert.match(structure, /lg-tabs/);
  assert.match(palette, /lg-modal/);
  assert.match(config, /lg-modal/);
  assert.match(config, /lg-tabs/);
});

test('Lumen-Glide 缓动令牌、滑动药丸指示器与控件原语就绪', () => {
  const css = read('frontend/styles/main.css');
  const js = read('js/src/liquid-glass.js');

  assert.ok(css.includes('--glide-ease: cubic-bezier(0.22, 0.8, 0.2, 1);'));
  assert.ok(css.includes('.lg-tabs[data-glide-ready="true"]::before'));
  assert.ok(css.includes('.folio-seg[data-glide-ready="true"]::before'));
  assert.ok(css.includes('.lg-switch'));
  assert.ok(css.includes('.lg-progress'));
  assert.ok(css.includes('.lg-accordion-content'));
  assert.ok(css.includes('.lg-roll'));
  assert.ok(css.includes('[data-glide-menu]'));

  assert.match(js, /--glide-x/);
  assert.match(js, /--glide-w/);
  assert.match(js, /data-glide-ready/);
  assert.match(js, /MutationObserver/);
  assert.match(js, /ResizeObserver/);
});
