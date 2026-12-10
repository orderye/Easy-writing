(() => {
  if (typeof window === 'undefined' || typeof document === 'undefined') return;
  if (window.__easyWritingLiquidGlassInit) return;
  window.__easyWritingLiquidGlassInit = true;

  const TARGET_SELECTOR =
    '.lg-btn, .lg-btn-tinted, .lg-btn-danger, .lg-group, .lg-bubble, .lg-popover, .lg-card, .lg-modal';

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
})();
