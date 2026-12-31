/* M-ID · Hold to delete (Studio only, loaded from the /studio layer)
 * Every delete or remove button in the Studio (list items such as links and songs, categories, device names,
 * the theme background, lyrics) now needs a press-and-hold. A quick click only shows "Hold to delete".
 * When the hold finishes, the button's own click runs exactly as before, so nothing else changes.
 * Keyboard users hold Enter or Space. Assistive-tech users, who can't hold, press once to arm and once more within 4 seconds.
 * Only the way a delete is confirmed changes; what the buttons do is untouched. */
(function () {
  'use strict';
  var SEL = '[data-mxs-del],[data-mxs-catdel],[data-dkg-del],[data-dkbg-clear],[data-lyr-clear]';
  var HOLD_MS = 900, ARM_MS = 4000;
  var timer = 0, target = null, armedEl = null, armedAt = 0, lastHold = 0, releasing = false, afterHold = null, afterHoldTimer = 0;

  function dropAfterHoldSoon() {
    clearTimeout(afterHoldTimer);
    afterHoldTimer = setTimeout(function () { afterHold = null; }, 600);
  }

  function deleteTarget(el) { return el && el.closest ? el.closest(SEL) : null; }

  function setFill(el, on) {
    el.classList.toggle('hd-holding', !!on);
    if (!on) el.style.removeProperty('--hd-p');
  }

  function clearHold() {
    clearTimeout(timer); timer = 0;
    if (target) { setFill(target, false); target = null; }
  }

  function hint(el, text) {
    var h = el.querySelector('.hd-hint');
    if (!h) { h = document.createElement('span'); h.className = 'hd-hint'; h.setAttribute('aria-live', 'polite'); el.appendChild(h); }
    h.textContent = text;
    clearTimeout(el._hdHint);
    el._hdHint = setTimeout(function () { h.textContent = ''; }, 1800);
  }

  function startHold(el) {
    if (timer || el.disabled) return;
    clearHold();
    target = el; lastHold = Date.now();
    setFill(el, true);
    var t0 = Date.now();
    (function tick() {
      if (target !== el) return;
      var p = Math.min(1, (Date.now() - t0) / HOLD_MS);
      el.style.setProperty('--hd-p', String(p));
      if (p >= 1) { finish(el); return; }
      timer = requestAnimationFrame(tick);
    })();
  }

  function finish(el) {
    clearHold();
    armedEl = el; armedAt = Date.now();
    releasing = true;
    try { el.click(); } finally { releasing = false; armedEl = null; }
    // the browser also sends a click when the finger lifts: swallow that one too
    afterHold = el; clearTimeout(afterHoldTimer);
  }

  document.addEventListener('pointerdown', function (e) {
    var el = deleteTarget(e.target);
    if (!el || e.button > 0) return;
    startHold(el);
  }, true);

  ['pointerup', 'pointerleave', 'pointercancel'].forEach(function (type) {
    document.addEventListener(type, function (e) {
      if (target && target !== armedEl) clearHold();
      // the browser's click for a finished hold comes on release: keep that swallow alive until then
      if (afterHold && type === 'pointerup') dropAfterHoldSoon();
    }, true);
  });

  document.addEventListener('keydown', function (e) {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    var el = deleteTarget(e.target);
    if (!el || e.repeat) return;
    e.preventDefault();
    startHold(el);
  }, true);

  document.addEventListener('keyup', function (e) {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    if (target && target !== armedEl) clearHold();
    if (afterHold) dropAfterHoldSoon();
  }, true);

  document.addEventListener('click', function (e) {
    var el = deleteTarget(e.target);
    if (!el) return;
    if (releasing && el === armedEl) return; // the hold has finished: let the button do its job
    if (afterHold === el && e.detail > 0) { e.preventDefault(); e.stopImmediatePropagation(); afterHold = null; return; } // the click from lifting a finished hold
    var recentHold = Date.now() - lastHold < 1200;
    if (!recentHold && armedEl === el && Date.now() - armedAt < ARM_MS) { armedEl = null; return; } // second press: let it through
    e.preventDefault();
    e.stopImmediatePropagation();
    if (recentHold) { hint(el, 'Keep holding to delete'); return; }
    // no hold: an assistive-tech press. Arm once, then a second press within the window deletes
    armedEl = el; armedAt = Date.now();
    hint(el, 'Press again to delete');
  }, true);
})();
