/* Star zoom intro and small page helpers for the Rust app. */
(function () {
  function starIntro() {
    if (window.__midStarDone) return;
    window.__midStarDone = true;
    if (window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    var el = document.createElement('div');
    el.id = 'star-intro';
    el.style.cssText = 'position:fixed;inset:0;z-index:99999;background:transparent';
    document.body.appendChild(el);
    var W = innerWidth, H = innerHeight, cx = W / 2, cy = H / 2;
    var bg = (getComputedStyle(document.documentElement).getPropertyValue('--bg') || '#0f0d0e').trim() || '#0f0d0e';
    el.innerHTML = '<svg width="' + W + '" height="' + H + '" viewBox="0 0 ' + W + ' ' + H + '" style="display:block"><defs><mask id="star-intro-mask"><rect width="' + W + '" height="' + H + '" fill="#fff"/><path id="si-hole" fill="#000"/></mask></defs><rect width="' + W + '" height="' + H + '" fill="' + bg + '" mask="url(#star-intro-mask)"/><path id="si-ring" fill="none" stroke-linejoin="round"/></svg>';
    var hole = el.querySelector('#si-hole'), ring = el.querySelector('#si-ring');
    var base = Math.max(46, Math.min(74, Math.min(W, H) * 0.15));
    var Rmax = Math.hypot(W, H) / 2 / 0.3 * 1.12;
    var start = performance.now(), zoomAt = null, done = false;
    function star(R, rot) {
      var d = '';
      for (var i = 0; i < 10; i++) {
        var r = i % 2 ? R * 0.382 : R, a = -Math.PI / 2 + rot + i * Math.PI / 5;
        d += (i ? 'L' : 'M') + (cx + r * Math.cos(a)).toFixed(1) + ' ' + (cy + r * Math.sin(a)).toFixed(1);
      }
      return d + 'Z';
    }
    function frame(now) {
      if (done) return;
      var t = now - start, R = base, rot = 0, ringA = 1;
      if (zoomAt === null) {
        if (t < 450) R = base * (1 - Math.pow(1 - t / 450, 3));
        else R = base * (1 + 0.045 * Math.sin((t - 450) / 170));
        if (t > 800) zoomAt = now;
      } else {
        var u = Math.min(1, (now - zoomAt) / 1050);
        R = base * Math.pow(Rmax / base, u);
        rot = u * Math.PI * 0.8;
        ringA = 1 - Math.max(0, (u - 0.5) / 0.5);
        if (u >= 1) { done = true; el.remove(); return; }
      }
      var d = star(R, rot);
      hole.setAttribute('d', d);
      ring.setAttribute('d', d);
      ring.setAttribute('stroke', '#ff6a3d');
      ring.setAttribute('stroke-width', '2');
      ring.style.opacity = ringA;
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
    setTimeout(function () { if (!done) { done = true; el.remove(); } }, 4000);
  }
  window.__midStarIntro = starIntro;

  window.__midUpload = async function (file, token, kind) {
    var ext = (file.name.split('.').pop() || 'bin').toLowerCase().replace(/[^a-z0-9]/g, '') || 'bin';
    var uid = 'user';
    try { uid = JSON.parse(atob(token.split('.')[1].replace(/-/g, '+').replace(/_/g, '/'))).sub || uid; } catch (e) {}
    var path = uid + '/' + Date.now() + '-' + Math.random().toString(16).slice(2, 8) + '.' + ext;
    var res = await fetch('https://qebbuxixnqsqjuprfpyv.supabase.co/storage/v1/object/forum-media/' + path, {
      method: 'POST',
      headers: {
        apikey: 'sb_publishable_Qv4cn8rMnLdciXrOR6EjVg_AmG8vMIV',
        authorization: 'Bearer ' + token,
        'content-type': file.type || 'application/octet-stream',
        'x-upsert': 'false'
      },
      body: file
    });
    if (!res.ok) throw new Error('Upload failed');
    return 'https://qebbuxixnqsqjuprfpyv.supabase.co/storage/v1/object/public/forum-media/' + path;
  };

  window.__midRecord = function (video) {
    return navigator.mediaDevices.getUserMedia({ audio: true, video: !!video }).then(function (stream) {
      var chunks = [];
      var mime = video ? 'video/webm' : 'audio/webm';
      var rec = new MediaRecorder(stream, MediaRecorder.isTypeSupported(mime) ? { mimeType: mime } : undefined);
      rec.ondataavailable = function (e) { if (e.data && e.data.size) chunks.push(e.data); };
      var done = new Promise(function (resolve) {
        rec.onstop = function () {
          stream.getTracks().forEach(function (t) { t.stop(); });
          resolve(new Blob(chunks, { type: rec.mimeType || mime }));
        };
      });
      rec.start();
      window.__midStopRecord = function () { if (rec.state !== 'inactive') rec.stop(); };
      return done;
    });
  };
})();
