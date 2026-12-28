use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
export function apply_app_theme(theme) {
  const root = document.documentElement;
  try {
    localStorage.setItem('easywriting_theme', theme);
  } catch (e) {}

  root.classList.remove('theme-sepia', 'theme-midnight');
  if (theme === 'sepia') {
    root.classList.remove('dark');
    root.classList.add('theme-sepia');
    return;
  }

  let isDark = false;
  if (theme === 'dark') {
    isDark = true;
  } else if (theme === 'light') {
    isDark = false;
  } else {
    // system
    isDark = window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches;
  }

  if (isDark) {
    root.classList.add('dark');
  } else {
    root.classList.remove('dark');
  }
}

export function setup_theme_listener() {
  if (window.matchMedia) {
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    mq.addEventListener('change', (e) => {
      let stored = 'system';
      try {
        stored = localStorage.getItem('easywriting_theme') || 'system';
      } catch (err) {}
      if (stored === 'system') {
        if (e.matches) {
          document.documentElement.classList.add('dark');
        } else {
          document.documentElement.classList.remove('dark');
        }
      }
    });
  }
}

const appearanceDefaults = {
  background_style: 'liquid_glass',
  background_motion: 'system',
  transparency: 'system',
};

function normalizeAppearanceValue(key, value) {
  const allowed = {
    background_style: ['liquid_glass', 'liquid_blur', 'solid'],
    background_motion: ['system', 'on', 'off'],
    transparency: ['system', 'standard', 'reduced'],
  };
  return allowed[key].includes(value) ? value : appearanceDefaults[key];
}

export function apply_background_preferences(backgroundStyle, backgroundMotion, transparency) {
  const root = document.documentElement;
  const values = {
    background_style: normalizeAppearanceValue('background_style', backgroundStyle),
    background_motion: normalizeAppearanceValue('background_motion', backgroundMotion),
    transparency: normalizeAppearanceValue('transparency', transparency),
  };
  root.setAttribute('data-background', values.background_style);
  root.setAttribute('data-background-motion', values.background_motion);
  root.setAttribute('data-transparency', values.transparency);
  try {
    localStorage.setItem('easywriting_ui_background_style', values.background_style);
    localStorage.setItem('easywriting_ui_background_motion', values.background_motion);
    localStorage.setItem('easywriting_ui_transparency', values.transparency);
  } catch (e) {}
}

export function apply_appearance(theme, backgroundStyle, backgroundMotion, transparency) {
  apply_app_theme(theme);
  apply_background_preferences(backgroundStyle, backgroundMotion, transparency);
}

export function setup_appearance_listener() {
  if (window.__easyWritingAppearanceListener) {
    return;
  }
  window.__easyWritingAppearanceListener = true;

  const reapply = () => {
    const read = (key, fallback) => {
      try {
        return localStorage.getItem(key) || fallback;
      } catch (err) {
        return fallback;
      }
    };
    apply_background_preferences(
      read('easywriting_ui_background_style', appearanceDefaults.background_style),
      read('easywriting_ui_background_motion', appearanceDefaults.background_motion),
      read('easywriting_ui_transparency', appearanceDefaults.transparency),
    );
  };

  reapply();
  if (!window.matchMedia) {
    return;
  }
  const motion = window.matchMedia('(prefers-reduced-motion: reduce)');
  const reducedTransparency = window.matchMedia('(prefers-reduced-transparency: reduce)');
  [motion, reducedTransparency].forEach((query) => {
    if (query.addEventListener) {
      query.addEventListener('change', reapply);
    } else if (query.addListener) {
      query.addListener(reapply);
    }
  });
}

export function apply_glass_mode(mode) {
  const safe = mode === 'clear' ? 'clear' : 'frosted';
  document.documentElement.setAttribute('data-glass-mode', safe);
  try {
    localStorage.setItem('easywriting_glass_mode', safe);
  } catch (e) {}
}

export function apply_wallpaper(name) {
  const safe = name === 'sunset' ? 'sunset' : 'seascape';
  document.documentElement.setAttribute('data-wallpaper', safe);
  try {
    localStorage.setItem('easywriting_wallpaper', safe);
  } catch (e) {}
}

export function read_glass_mode() {
  try {
    return localStorage.getItem('easywriting_glass_mode') === 'clear' ? 'clear' : 'frosted';
  } catch (e) {
    return 'frosted';
  }
}

export function read_wallpaper() {
  try {
    return localStorage.getItem('easywriting_wallpaper') === 'sunset' ? 'sunset' : 'seascape';
  } catch (e) {
    return 'seascape';
  }
}

export function set_editor_style(fontSizePx, lineHeight) {
  const root = document.documentElement;
  if (fontSizePx && Number(fontSizePx) > 0) {
    root.style.setProperty('--editor-font-size', fontSizePx + 'px');
  }
  if (lineHeight && String(lineHeight).trim().length > 0) {
    root.style.setProperty('--editor-line-height', String(lineHeight));
  }
}
"#)]
extern "C" {
    pub fn apply_app_theme(theme: &str);
    pub fn setup_theme_listener();
    pub fn apply_appearance(theme: &str, background_style: &str, background_motion: &str, transparency: &str);
    pub fn apply_background_preferences(background_style: &str, background_motion: &str, transparency: &str);
    pub fn setup_appearance_listener();
    pub fn apply_glass_mode(mode: &str);
    pub fn apply_wallpaper(name: &str);
    pub fn read_glass_mode() -> String;
    pub fn read_wallpaper() -> String;
    pub fn set_editor_style(font_size_px: u32, line_height: &str);
}
