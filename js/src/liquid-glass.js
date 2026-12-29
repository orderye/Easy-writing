(() => {
  if (typeof window === 'undefined' || typeof document === 'undefined') return;
  if (window.__easyWritingLiquidGlassInit) return;
  window.__easyWritingLiquidGlassInit = true;

  const TARGET_SELECTOR =
    '.lg-btn, .lg-btn-tinted, .lg-btn-danger, .lg-group, .lg-bubble, .lg-popover, .lg-card, .lg-modal';
  const GLIDE_TRACK_SELECTOR = '.folio-seg, .lg-tabs, [data-glide-track]';
  const GLIDE_ACTIVE_SELECTOR =
    '[aria-selected="true"], [aria-pressed="true"], [data-active="true"]';
  const GLIDE_MENU_SELECTOR = '[data-glide-menu]';

  const isDisabled = () => {
    const root = document.documentElement;
    if (root.getAttribute('data-transparency') === 'reduced') return true;
    if (root.getAttribute('data-background-motion') === 'off') return true;
    if (
      window.matchMedia &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches
    ) {
      return true;
    }
    return false;
  };

  const isMotionReduced = () => {
    const root = document.documentElement;
    if (root.getAttribute('data-background-motion') === 'off') return true;
    return Boolean(
      window.matchMedia &&
        window.matchMedia('(prefers-reduced-motion: reduce)').matches,
    );
  };

  let activeEl = null;
  let rafId = 0;
  let pendingX = 0;
  let pendingY = 0;

  const flush = () => {
    rafId = 0;
    if (!activeEl || !activeEl.isConnected) return;
    const rect = activeEl.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    const mx = Math.max(0, Math.min(100, ((pendingX - rect.left) / rect.width) * 100));
    const my = Math.max(0, Math.min(100, ((pendingY - rect.top) / rect.height) * 100));
    activeEl.style.setProperty('--lg-mx', `${mx.toFixed(1)}%`);
    activeEl.style.setProperty('--lg-my', `${my.toFixed(1)}%`);
  };

  const syncTrack = (track) => {
    if (!track || !track.isConnected) return;
    const active = track.querySelector(GLIDE_ACTIVE_SELECTOR);
    if (!active || !active.offsetParent) {
      track.removeAttribute('data-glide-ready');
      return;
    }
    const w = active.offsetWidth;
    const h = active.offsetHeight;
    if (w <= 0 || h <= 0) {
      track.removeAttribute('data-glide-ready');
      return;
    }
    const wasReady = track.getAttribute('data-glide-ready') === 'true';
    track.style.setProperty('--glide-x', `${active.offsetLeft}px`);
    track.style.setProperty('--glide-y', `${active.offsetTop}px`);
    track.style.setProperty('--glide-w', `${w}px`);
    track.style.setProperty('--glide-h', `${h}px`);
    if (!wasReady) {
      track.setAttribute('data-glide-init', 'true');
      // Commit initial coordinates before enabling transitions so the pill does not fly from (0,0).
      void track.offsetWidth;
      track.setAttribute('data-glide-ready', 'true');
      window.requestAnimationFrame(() => {
        track.removeAttribute('data-glide-init');
      });
    }
  };

  const trackedSet = new WeakSet();
  const resizeObserver =
    typeof ResizeObserver === 'function'
      ? new ResizeObserver((entries) => {
          for (const entry of entries) {
            const track = entry.target.closest
              ? entry.target.closest(GLIDE_TRACK_SELECTOR)
              : entry.target;
            if (track) scheduleTrackSync(track);
          }
        })
      : null;

  const pendingTracks = new Set();
  let trackRaf = 0;

  const flushTracks = () => {
    trackRaf = 0;
    pendingTracks.forEach((track) => syncTrack(track));
    pendingTracks.clear();
  };

  const scheduleTrackSync = (track) => {
    if (!track) return;
    pendingTracks.add(track);
    if (!trackRaf) {
      trackRaf = window.requestAnimationFrame(flushTracks);
    }
  };

  const scanTracks = (root = document) => {
    if (!root || !root.querySelectorAll) return;
    const list = root.querySelectorAll(GLIDE_TRACK_SELECTOR);
    list.forEach((track) => {
      if (resizeObserver && !trackedSet.has(track)) {
        trackedSet.add(track);
        resizeObserver.observe(track);
      }
      scheduleTrackSync(track);
    });
    if (root.matches && root.matches(GLIDE_TRACK_SELECTOR)) {
      if (resizeObserver && !trackedSet.has(root)) {
        trackedSet.add(root);
        resizeObserver.observe(root);
      }
      scheduleTrackSync(root);
    }
  };

  const initGlide = () => {
    scanTracks(document);
    if (typeof MutationObserver === 'function' && document.body) {
      const mo = new MutationObserver((mutations) => {
        for (const m of mutations) {
          if (m.type === 'attributes') {
            const el = m.target;
            const track = el && el.closest ? el.closest(GLIDE_TRACK_SELECTOR) : null;
            if (track) scheduleTrackSync(track);
          } else if (m.type === 'childList') {
            m.addedNodes.forEach((node) => {
              if (node && node.nodeType === 1) {
                scanTracks(node);
                const parentTrack = node.closest ? node.closest(GLIDE_TRACK_SELECTOR) : null;
                if (parentTrack) scheduleTrackSync(parentTrack);
              }
            });
          }
        }
      });
      mo.observe(document.body, {
        childList: true,
        subtree: true,
        attributes: true,
        attributeFilter: ['aria-selected', 'aria-pressed', 'data-active'],
      });
    }
    window.addEventListener('resize', () => scanTracks(document), { passive: true });
    if (document.fonts && document.fonts.ready) {
      document.fonts.ready.then(() => scanTracks(document)).catch(() => {});
    }
  };

  // Glide hover indicator for opt-in menus ([data-glide-menu])
  document.addEventListener(
    'pointerover',
    (ev) => {
      if (isMotionReduced()) return;
      const menu = ev.target && ev.target.closest ? ev.target.closest(GLIDE_MENU_SELECTOR) : null;
      if (!menu) return;
      const item = ev.target.closest('button, a, [role="menuitem"], [role="option"]');
      if (!item || !menu.contains(item)) return;
      menu.style.setProperty('--glide-hx', `${item.offsetLeft}px`);
      menu.style.setProperty('--glide-hy', `${item.offsetTop}px`);
      menu.style.setProperty('--glide-hw', `${item.offsetWidth}px`);
      menu.style.setProperty('--glide-hh', `${item.offsetHeight}px`);
      menu.setAttribute('data-glide-hover', 'true');
    },
    { passive: true },
  );

  document.addEventListener(
    'pointerout',
    (ev) => {
      const menu = ev.target && ev.target.closest ? ev.target.closest(GLIDE_MENU_SELECTOR) : null;
      if (!menu) return;
      if (ev.relatedTarget && menu.contains(ev.relatedTarget)) return;
      menu.removeAttribute('data-glide-hover');
    },
    { passive: true },
  );

  document.addEventListener(
    'pointermove',
    (ev) => {
      if (isDisabled()) return;
      const target = ev.target && ev.target.closest ? ev.target.closest(TARGET_SELECTOR) : null;
      if (activeEl && activeEl !== target) {
        activeEl.removeAttribute('data-lg-hover');
      }
      if (!target) {
        activeEl = null;
        return;
      }
      activeEl = target;
      activeEl.setAttribute('data-lg-hover', 'true');
      pendingX = ev.clientX;
      pendingY = ev.clientY;
      if (!rafId) {
        rafId = window.requestAnimationFrame(flush);
      }
    },
    { passive: true },
  );

  document.addEventListener(
    'pointerleave',
    () => {
      if (activeEl) {
        activeEl.removeAttribute('data-lg-hover');
        activeEl = null;
      }
    },
    { passive: true },
  );

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initGlide, { once: true });
  } else {
    initGlide();
  }
})();
