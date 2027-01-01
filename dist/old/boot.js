/* Star zoom intro, uploads, recording, and calls for the Rust app. */
(function () {
  var SUPABASE = 'https://qebbuxixnqsqjuprfpyv.supabase.co';
  var KEY = 'sb_publishable_Qv4cn8rMnLdciXrOR6EjVg_AmG8vMIV';
  try {
    var savedMode = localStorage.getItem('mid.mode');
    if (savedMode === 'light' || savedMode === 'dark') document.documentElement.setAttribute('data-mode', savedMode);
    var hash = location.hash.charAt(0) === '#' ? location.hash.slice(1) : '';
    var incoming = new URLSearchParams(hash);
    var access = incoming.get('access_token') || '';
    if (access) {
      localStorage.setItem('mid.session', JSON.stringify({
        access_token: access,
        refresh_token: incoming.get('refresh_token') || '',
        email: ''
      }));
    }
  } catch (e) {}

  function starPath(cx, cy, R, rot) {
    var d = '';
    for (var i = 0; i < 10; i++) {
      var r = i % 2 ? R * 0.382 : R;
      var a = -Math.PI / 2 + rot + i * Math.PI / 5;
      d += (i ? 'L' : 'M') + (cx + r * Math.cos(a)).toFixed(1) + ' ' + (cy + r * Math.sin(a)).toFixed(1);
    }
    return d + 'Z';
  }

  function starIntro(force) {
    if (!force && window.__midStarDone) return;
    if (!force) window.__midStarDone = true;
    if (window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    var old = document.getElementById('star-intro');
    if (old) old.remove();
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
    function frame(now) {
      if (done) return;
      var t = now - start, R = base, rot = 0, ringA = 1;
      if (zoomAt === null) {
        if (t < 450) {
          var u0 = t / 450, c = 1.70158;
          R = base * (1 + (c + 1) * Math.pow(u0 - 1, 3) + c * Math.pow(u0 - 1, 2));
        } else R = base * (1 + 0.045 * Math.sin((t - 450) / 170));
        if (t > 900) zoomAt = now;
      } else {
        var u = Math.min(1, (now - zoomAt) / 1050);
        var e = u < 0.5 ? 4 * u * u * u : 1 - Math.pow(-2 * u + 2, 3) / 2;
        R = base * Math.pow(Rmax / base, e);
        rot = e * Math.PI * 0.8;
        ringA = 1 - Math.max(0, (u - 0.5) / 0.5);
        if (u >= 1) { done = true; el.remove(); return; }
      }
      var d = starPath(cx, cy, R, rot);
      hole.setAttribute('d', d);
      ring.setAttribute('d', d);
      ring.setAttribute('stroke', '#ff6a3d');
      ring.setAttribute('stroke-width', String(2 + R * 0.012));
      ring.style.opacity = String(ringA);
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
    setTimeout(function () { if (!done) { done = true; el.remove(); } }, 4000);
  }
  window.__midStarIntro = starIntro;

  function b64url(buf) {
    var bytes = new Uint8Array(buf), s = '';
    for (var i = 0; i < bytes.length; i++) s += String.fromCharCode(bytes[i]);
    return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/g, '');
  }
  window.__midGoogle = function () {
    var redirect = location.origin + '/';
    location.href = SUPABASE + '/auth/v1/authorize?provider=google&redirect_to=' + encodeURIComponent(redirect);
  };
  window.__midGoogleFinish = async function () {
    var code = new URLSearchParams(location.search).get('code');
    var verifier = sessionStorage.getItem('mid.pkce') || '';
    if (!code || !verifier) return '';
    var res = await fetch(SUPABASE + '/auth/v1/token?grant_type=pkce', {
      method: 'POST',
      headers: { apikey: KEY, 'content-type': 'application/json' },
      body: JSON.stringify({ auth_code: code, code_verifier: verifier })
    });
    if (!res.ok) return '';
    var data = await res.json();
    sessionStorage.removeItem('mid.pkce');
    return JSON.stringify({ access_token: data.access_token || '', refresh_token: data.refresh_token || '' });
  };
  if (document.body) starIntro(false);
  else document.addEventListener('DOMContentLoaded', function () { starIntro(false); });

  window.__midUpload = async function (file, token, kind) {
    var name = (file && file.name) || (kind === 'vid' ? 'note.webm' : kind === 'aud' ? 'note.webm' : 'photo.jpg');
    var ext = (name.split('.').pop() || 'bin').toLowerCase().replace(/[^a-z0-9]/g, '') || 'bin';
    var uid = 'user';
    try { uid = JSON.parse(atob(token.split('.')[1].replace(/-/g, '+').replace(/_/g, '/'))).sub || uid; } catch (e) {}
    var path = uid + '/' + Date.now() + '-' + Math.random().toString(16).slice(2, 8) + '.' + ext;
    var res = await fetch(SUPABASE + '/storage/v1/object/forum-media/' + path, {
      method: 'POST',
      headers: {
        apikey: KEY,
        authorization: 'Bearer ' + token,
        'content-type': file.type || 'application/octet-stream',
        'x-upsert': 'false'
      },
      body: file
    });
    if (!res.ok) throw new Error('Upload failed');
    return SUPABASE + '/storage/v1/object/public/forum-media/' + path;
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
      window.__midRecordStream = stream;
      window.__midRecordPending = done;
      return done;
    });
  };

  function authHeaders(token) {
    return { apikey: KEY, authorization: 'Bearer ' + token, 'content-type': 'application/json', prefer: 'return=representation' };
  }

  window.__midCall = {
    pc: null,
    local: null,
    timer: null,
    room: '',
    token: '',
    uid: '',
    async start(room, token, video, caller) {
      this.stop(false);
      this.room = room;
      this.token = token;
      try { this.uid = JSON.parse(atob(token.split('.')[1].replace(/-/g, '+').replace(/_/g, '/'))).sub || ''; } catch (e) { this.uid = ''; }
      this.local = await navigator.mediaDevices.getUserMedia({ audio: true, video: !!video });
      var localEl = document.getElementById('mid-local');
      if (localEl) { localEl.srcObject = this.local; localEl.muted = true; localEl.play().catch(function () {}); }
      this.pc = new RTCPeerConnection({ iceServers: [{ urls: 'stun:stun.l.google.com:19302' }] });
      var self = this;
      this.local.getTracks().forEach(function (t) { self.pc.addTrack(t, self.local); });
      this.pc.ontrack = function (ev) {
        var remote = document.getElementById('mid-remote');
        if (remote) { remote.srcObject = ev.streams[0]; remote.play().catch(function () {}); }
      };
      this.pc.onicecandidate = function (ev) {
        if (ev.candidate) self.signal('ice', { candidate: ev.candidate });
      };
      if (caller) {
        await this.signal('ring', { video: !!video });
        var offer = await this.pc.createOffer();
        await this.pc.setLocalDescription(offer);
        await this.signal('offer', { sdp: offer });
      }
      var seen = {};
      this.timer = setInterval(function () { self.poll(seen); }, 900);
      this.poll(seen);
    },
    async signal(kind, payload) {
      await fetch(SUPABASE + '/rest/v1/mid_call_signals', {
        method: 'POST',
        headers: authHeaders(this.token),
        body: JSON.stringify({ room: this.room, sender: this.uid, kind: kind, payload: payload || {} })
      });
    },
    async poll(seen) {
      if (!this.room) return;
      var res = await fetch(SUPABASE + '/rest/v1/mid_call_signals?room=eq.' + encodeURIComponent(this.room) + '&order=created_at.asc&select=id,sender,kind,payload', { headers: authHeaders(this.token) });
      if (!res.ok) return;
      var rows = await res.json();
      for (var i = 0; i < rows.length; i++) {
        var row = rows[i];
        if (seen[row.id] || row.sender === this.uid) continue;
        seen[row.id] = true;
        if (row.kind === 'offer' && this.pc) {
          await this.pc.setRemoteDescription(row.payload.sdp);
          var answer = await this.pc.createAnswer();
          await this.pc.setLocalDescription(answer);
          await this.signal('answer', { sdp: answer });
        } else if (row.kind === 'answer' && this.pc && !this.pc.currentRemoteDescription) {
          await this.pc.setRemoteDescription(row.payload.sdp);
        } else if (row.kind === 'ice' && this.pc && row.payload.candidate) {
          try { await this.pc.addIceCandidate(row.payload.candidate); } catch (e) {}
        } else if (row.kind === 'hangup') {
          this.stop(false);
        }
      }
    },
    stop(hangup) {
      if (hangup && this.room && this.token) this.signal('hangup', {});
      if (this.timer) clearInterval(this.timer);
      this.timer = null;
      if (this.pc) this.pc.close();
      this.pc = null;
      if (this.local) this.local.getTracks().forEach(function (t) { t.stop(); });
      this.local = null;
      this.room = '';
    }
  };
  window.__midFeed = function () {
    var swipe = document.querySelector('.fm-swipe');
    if (!swipe) return;
    function sync() {
      var best = null, bestScore = 0.55;
      swipe.querySelectorAll('.fm-slide').forEach(function (slide) {
        var box = slide.getBoundingClientRect();
        var visible = Math.min(box.bottom, innerHeight) - Math.max(box.top, 0);
        var score = visible / Math.max(1, box.height);
        if (score > bestScore) { bestScore = score; best = slide; }
      });
      swipe.querySelectorAll('video').forEach(function (video) {
        var slide = video.closest('.fm-slide');
        if (slide && slide === best && slide.dataset.paused !== '1') {
          video.muted = false;
          video.play().catch(function () { video.muted = true; video.play().catch(function () {}); });
        } else {
          video.pause();
        }
      });
    }
    swipe.onscroll = sync;
    sync();
  };
  var lastFeedTap = 0;
  if (!window.__midFeedTap) {
  window.__midFeedTap = true;
  document.addEventListener('click', function (e) {
    var slide = e.target && e.target.closest && e.target.closest('.fm-slide');
    if (!slide || e.target.closest('.fm-slide-rail, .fm-comments, button, a, input, textarea')) return;
    var video = slide.querySelector('video');
    if (!video) return;
    var now = Date.now();
    if (now - lastFeedTap < 450) return;
    lastFeedTap = now;
    if (video.paused) {
      slide.dataset.paused = '0';
      slide.classList.remove('paused');
      video.play().catch(function () {});
    } else {
      slide.dataset.paused = '1';
      video.pause();
      slide.classList.add('paused');
    }
  });
  }

  function tapFeel(e) {
    var hit = e.target && e.target.closest && e.target.closest('button, .btn, .tile, .dock-i, .sh-item, .shop-buy, .tab, .mode-switch');
    if (!hit) return;
    hit.classList.remove('tap-pop');
    void hit.offsetWidth;
    hit.classList.add('tap-pop');
    try {
      var ctx = window.__midAudio || (window.__midAudio = new (window.AudioContext || window.webkitAudioContext)());
      var osc = ctx.createOscillator(), gain = ctx.createGain();
      osc.frequency.value = 620; gain.gain.value = 0.03;
      osc.connect(gain); gain.connect(ctx.destination);
      osc.start(); osc.stop(ctx.currentTime + 0.04);
    } catch (err) {}
    if (navigator.vibrate) try { navigator.vibrate(8); } catch (err) {}
  }
  document.addEventListener('pointerdown', tapFeel, true);
})();
