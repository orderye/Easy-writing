import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (rel) => fs.readFileSync(path.join(rootDir, rel), 'utf8');
const css = read('frontend/styles/main.css');
const keys = read('shared-types/src/settings_keys.rs');
const bridge = read('frontend/src/bridge/theme.rs');
const html = read('frontend/index.html');
const config = read('tailwind.config.js');

test('外观设置键已注册并自动继承本机设置', () => {
  for (const [name, value] of [
    ['UI_BACKGROUND_STYLE', 'ui_background_style'],
    ['UI_BACKGROUND_MOTION', 'ui_background_motion'],
    ['UI_TRANSPARENCY', 'ui_transparency'],
  ]) {
    assert.match(keys, new RegExp(`pub const ${name}: &str = "${value}";`));
    assert.match(keys, new RegExp(`ALL_KEYS: &\\[&str\\] = &\\[[\\s\\S]*?\\b${name},`));
  }
  assert.match(keys, /pub const LOCAL_ONLY_KEYS: &\[&str\] = ALL_KEYS;/);
});

test('CSS 定义语义令牌、四种表面与高不透明纸面', () => {
  for (const token of [
    '--app-bg', '--surface-panel', '--surface-raised', '--surface-modal',
    '--surface-subtle', '--paper-bg', '--text-primary', '--text-secondary',
    '--border-color', '--accent-color', '--success-color', '--warning-color',
    '--danger-color', '--info-color',
  ]) {
    assert.ok(css.includes(`${token}:`), `缺少令牌 ${token}`);
  }
  for (const surface of ['surface-panel', 'surface-raised', 'surface-modal', 'surface-subtle', 'paper-surface']) {
    assert.match(css, new RegExp(`\\.${surface}\\s*\\{`));
  }
  assert.ok(css.includes('--paper-bg: rgba(255, 255, 255, 0.97)'));
  assert.ok(css.includes('--paper-bg: rgba(15, 23, 42, 0.97)'));
});

test('CSS 背景模式与可访问性降级完整', () => {
  for (const selector of [
    'data-background="liquid_glass"', 'data-background="liquid_blur"',
    'data-background-motion="system"', 'data-background-motion="on"', 'data-background-motion="off"',
    'data-transparency="reduced"', 'prefers-reduced-motion: reduce',
    'prefers-reduced-transparency: reduce', 'forced-colors: active',
    ':focus-visible', '::-webkit-scrollbar',
  ]) {
    assert.ok(css.includes(selector), `缺少 ${selector}`);
  }
  assert.ok(css.includes('@keyframes liquid-glass-drift'));
  assert.ok(css.includes('animation: none !important'));
  assert.ok(css.includes('backdrop-filter: none'));
});

test('外观桥接导出 API 并持久化三个属性', () => {
  for (const fn of ['apply_appearance', 'apply_background_preferences', 'setup_appearance_listener']) {
    assert.ok(bridge.includes(`function ${fn}(`));
    assert.ok(bridge.includes(`pub fn ${fn}(`));
  }
  assert.ok(bridge.includes("root.setAttribute('data-background'"));
  assert.ok(bridge.includes("root.setAttribute('data-background-motion'"));
  assert.ok(bridge.includes("root.setAttribute('data-transparency'"));
  assert.ok(bridge.includes('(prefers-reduced-transparency: reduce)'));
});

test('inline_js 必须导出所有 Rust extern 声明的函数，否则 WASM 入口整包加载失败', () => {
  const inline = bridge.match(/inline_js = r#"([\s\S]*?)"#\)/)[1];
  const externs = [...bridge.matchAll(/pub fn (\w+)\(/g)].map((match) => match[1]);
  assert.ok(externs.length > 0);
  for (const fn of externs) {
    assert.match(
      inline,
      new RegExp(`export function ${fn}\\(`),
      `inline_js 缺少 export function ${fn}，会导致整个 WASM 模块无法加载（开屏空白）`,
    );
  }
});

test('桥接运行时校验白名单、缓存与监听幂等', () => {
  const source = bridge.match(/inline_js = r#"([\s\S]*?)"#\)/)[1].replace(/export function /g, 'function ');
  const attrs = new Map();
  const classes = new Set();
  const store = new Map();
  const listeners = [];
  const queries = ['(prefers-reduced-motion: reduce)', '(prefers-reduced-transparency: reduce)'].map((media) => ({
    media,
    addEventListener: (_event, fn) => listeners.push(fn),
  }));
  const context = vm.createContext({
    window: { matchMedia: (media) => queries.find((query) => query.media === media) },
    document: { documentElement: {
      classList: {
        remove: (...names) => names.forEach((name) => classes.delete(name)),
        add: (name) => classes.add(name),
      },
      setAttribute: (name, value) => attrs.set(name, value),
    } },
    localStorage: {
      setItem: (key, value) => store.set(key, value),
      getItem: (key) => store.get(key) ?? null,
    },
  });
  vm.runInContext(`${source}\nthis.api = { apply_appearance, apply_background_preferences, setup_appearance_listener };`, context);
  context.api.apply_appearance('sepia', 'liquid_blur', 'on', 'reduced');
  assert.equal(attrs.get('data-background'), 'liquid_blur');
  assert.equal(attrs.get('data-background-motion'), 'on');
  assert.equal(attrs.get('data-transparency'), 'reduced');
  assert.equal(store.get('easywriting_ui_background_style'), 'liquid_blur');
  assert.ok(classes.has('theme-sepia'));
  context.api.apply_background_preferences('invalid', 'invalid', 'invalid');
  assert.equal(attrs.get('data-background'), 'liquid_glass');
  assert.equal(attrs.get('data-background-motion'), 'system');
  assert.equal(attrs.get('data-transparency'), 'system');
  context.api.apply_background_preferences('solid', 'off', 'standard');
  context.api.setup_appearance_listener();
  context.api.setup_appearance_listener();
  assert.equal(listeners.length, 2);
  listeners.forEach((fn) => fn());
  assert.equal(attrs.get('data-background'), 'solid');
  assert.equal(attrs.get('data-background-motion'), 'off');
});

test('启动脚本提前恢复外观且 body 不写死表面', () => {
  assert.match(html, /<script>[\s\S]*easywriting_ui_background_style[\s\S]*data-background/);
  assert.match(html, /<script>[\s\S]*easywriting_theme[\s\S]*classList\.toggle/);
  assert.ok(!/<body[^>]*bg-slate-/.test(html));
});

test('Tailwind 3 兼容缺失源码工具类', () => {
  for (const token of ['750', '850', '13:', 'xs:', "'2xs'", 'boxShadow', 'backdropBlur']) {
    assert.ok(config.includes(token), `Tailwind 配置缺少 ${token}`);
  }
  assert.match(read('package.json'), /"tailwindcss": "\^3\.4\.19"/);
  for (const utility of ['.outline-hidden', '.animate-in', '.fade-in', '.zoom-in-95']) {
    assert.ok(css.includes(utility), `CSS 缺少兼容工具类 ${utility}`);
  }
});

test('启动占位避免开屏静默空白，挂载后自动隐藏', () => {
  assert.match(html, /id="boot-fallback"/);
  assert.match(html, /正在打开工作台/);
  assert.match(html, /data-boot-label/);
  assert.match(css, /\.boot-fallback\s*\{/);
  assert.match(css, /\.boot-fallback\[hidden\]/);
  const shell = read('frontend/src/components/layout/app_shell.rs');
  assert.match(shell, /get_element_by_id\("boot-fallback"\)/);
  assert.match(shell, /set_attribute\("hidden", ""\)/);
});
