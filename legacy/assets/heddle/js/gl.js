// Draws like a 2D canvas, but on the graphics chip: every shape in a frame goes out as one batch, with smooth edges.
// It knows only the calls the illustrations use. Filled shapes are convex, or two matching sides (a ribbon).
const VERT = `#version 300 es
in vec2 p; in vec2 u; in vec2 k; in vec3 s; uniform vec2 size; out vec2 U; flat out float R; out float A; out vec3 S;
void main(){ gl_Position = vec4(p / size * vec2(2, -2) + vec2(-1, 1), 0, 1); U = u; R = k.x; A = k.y; S = s; }`
const FRAG = `#version 300 es
precision highp float; in vec2 U; flat in float R; in float A; in vec3 S; uniform sampler2D ramps; out vec4 o;
void main(){
  float t = R < 0. ? length(U) : U.x, row = R < 0. ? -R - 1. : R;
  vec4 c = texture(ramps, vec2((clamp(t, 0., 1.) * 255. + .5) / 256., (row + .5) / 512.));
  float a = c.a * A * clamp(S.z + .5 - length(S.xy), 0., 1.);
  float n = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715)))) - .5;
  o = vec4(c.rgb * a, a) + n / 255. * step(.002, a);
}`
const ROWS = 512, SIZE = 9
const seen = new Map()
function rgba(s) {
  let c = seen.get(s); if (c) return c
  if (s[0] === '#') { const h = s.length === 4 ? [...s.slice(1)].map(x => x + x).join('') : s.slice(1); c = [0, 2, 4].map(i => parseInt(h.slice(i, i + 2), 16)).concat(1) }
  else { c = s.slice(s.indexOf('(') + 1, -1).split(',').map(Number); if (c.length < 4) c.push(1) }
  seen.set(s, c); return c
}
class Gradient {
  constructor(radial, a) { this.radial = radial; this.a = a; this.stops = []; this.key = 'g' }
  addColorStop(t, c) { this.stops.push([t, c]); this.key += t + c }
}

export class Ink {
  static make(canvas) { const gl = canvas.getContext('webgl2', { alpha: true, antialias: false, depth: false, premultipliedAlpha: true, powerPreference: 'high-performance' }); return gl ? new Ink(canvas, gl) : null }
  constructor(canvas, gl) {
    this.canvas = canvas; this.gl = gl; this.V = new Float32Array(SIZE * 30000); this.I = new Uint32Array(120000); this.onback = null
    this.start()
    canvas.addEventListener('webglcontextlost', e => { e.preventDefault(); this.lost = true })
    canvas.addEventListener('webglcontextrestored', () => { this.start(); this.lost = false; this.onback?.() })
  }
  start() {
    const gl = this.gl, pr = gl.createProgram()
    for (const [t, src] of [[gl.VERTEX_SHADER, VERT], [gl.FRAGMENT_SHADER, FRAG]]) { const s = gl.createShader(t); gl.shaderSource(s, src); gl.compileShader(s); gl.attachShader(pr, s) }
    gl.linkProgram(pr); gl.useProgram(pr); this.size = gl.getUniformLocation(pr, 'size')
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer())
    let at = 0; for (const [n, c] of [['p', 2], ['u', 2], ['k', 2], ['s', 3]]) { const l = gl.getAttribLocation(pr, n); gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, c, gl.FLOAT, false, SIZE * 4, at * 4); at += c }
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture()); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 256, ROWS, 0, gl.RGBA, gl.UNSIGNED_BYTE, null)
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v)
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.clearColor(0, 0, 0, 0)
    this.rows = new Map(); this.names = new Array(ROWS); this.next = 0; this.px = new Uint8Array(1024)
  }
  begin(w, h) { this.w = w; this.h = h; this.nv = this.ni = 0; this.m = [1, 0, 0, 1, 0, 0]; this.stack = []; this.subs = []; this.globalAlpha = 1; this.fillStyle = this.strokeStyle = '#000'; this.lineWidth = 1; this.lineCap = 'butt' }
  end() {
    if (this.lost) return
    const gl = this.gl; gl.viewport(0, 0, this.w, this.h); gl.uniform2f(this.size, this.w, this.h); gl.clear(gl.COLOR_BUFFER_BIT)
    gl.bufferData(gl.ARRAY_BUFFER, this.V.subarray(0, this.nv * SIZE), gl.STREAM_DRAW); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, this.I.subarray(0, this.ni), gl.STREAM_DRAW)
    gl.drawElements(gl.TRIANGLES, this.ni, gl.UNSIGNED_INT, 0)
  }

  // ---- where things are
  save() { this.stack.push([this.m, this.globalAlpha, this.fillStyle, this.strokeStyle, this.lineWidth, this.lineCap]) }
  restore() { const s = this.stack.pop(); if (s) [this.m, this.globalAlpha, this.fillStyle, this.strokeStyle, this.lineWidth, this.lineCap] = s }
  setTransform(...m) { this.m = m }
  transform(a, b, c, d, e, f) { const m = this.m; this.m = [m[0] * a + m[2] * b, m[1] * a + m[3] * b, m[0] * c + m[2] * d, m[1] * c + m[3] * d, m[0] * e + m[2] * f + m[4], m[1] * e + m[3] * f + m[5]] }
  translate(x, y) { this.transform(1, 0, 0, 1, x, y) }
  scale(x, y) { this.transform(x, 0, 0, y, 0, 0) }

  // ---- paths, kept in screen pixels
  beginPath() { this.subs = [] }
  moveTo(x, y) { const m = this.m; this.now = { p: [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]], shut: false }; this.subs.push(this.now) }
  lineTo(x, y) {
    if (!this.subs.length) return this.moveTo(x, y)
    const m = this.m, p = this.now.p, X = m[0] * x + m[2] * y + m[4], Y = m[1] * x + m[3] * y + m[5], n = p.length
    if (Math.abs(X - p[n - 2]) + Math.abs(Y - p[n - 1]) > .02) p.push(X, Y)
  }
  closePath() { const s = this.now; if (!s) return; s.shut = true; const p = s.p, n = p.length; if (n > 4 && Math.abs(p[0] - p[n - 2]) + Math.abs(p[1] - p[n - 1]) < .02) p.length = n - 2 }
  arc(x, y, r) { const n = 18; for (let i = 0; i < n; i++) { const a = i / n * 6.28319, X = x + r * Math.cos(a), Y = y + r * Math.sin(a); i ? this.lineTo(X, Y) : this.moveTo(X, Y) } this.closePath() }
  clearRect() {}

  // ---- colour
  createLinearGradient(x0, y0, x1, y1) { return new Gradient(false, [x0, y0, x1, y1]) }
  createRadialGradient(x, y, _, x1, y1, r) { return new Gradient(true, [x1, y1, r]) }
  row(key, stops) {
    let r = this.rows.get(key); if (r !== undefined) return r
    r = this.next; this.next = (r + 1) % ROWS; if (this.names[r]) this.rows.delete(this.names[r]); this.names[r] = key; this.rows.set(key, r)
    const px = this.px; let n = 0
    const S = stops.map(([t, c]) => [t, rgba(c)])
    for (let i = 0; i < 256; i++) {
      const t = i / 255; while (n < S.length - 1 && S[n + 1][0] < t) n++
      const a = S[n], b = S[n + 1] || a, f = b[0] > a[0] ? Math.max(0, Math.min(1, (t - a[0]) / (b[0] - a[0]))) : t < a[0] ? 0 : 1
      for (let k = 0; k < 4; k++) px[i * 4 + k] = Math.round((a[1][k] + (b[1][k] - a[1][k]) * f) * (k === 3 ? 255 : 1))
    }
    const gl = this.gl; gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, r, 256, 1, gl.RGBA, gl.UNSIGNED_BYTE, px)
    return r
  }
  // sets how colour runs across whatever is drawn next
  paint(style) {
    if (typeof style === 'string') { this.q = [0, 0, 0, 0, 0, 0]; this.r = this.row(style, [[0, style]]); return }
    const [a, b, c, d, e, f] = this.m, D = 1 / (a * d - b * c || 1e-9), ix = [d * D, -c * D, (c * f - d * e) * D], iy = [-b * D, a * D, (b * e - a * f) * D], g = style.a, r = this.row(style.key, style.stops)
    if (style.radial) { const k = 1 / g[2]; this.q = [ix[0] * k, ix[1] * k, (ix[2] - g[0]) * k, iy[0] * k, iy[1] * k, (iy[2] - g[1]) * k]; this.r = -r - 1 }
    else { const x = g[2] - g[0], y = g[3] - g[1], l = 1 / (x * x + y * y || 1e-9); this.q = [(ix[0] * x + iy[0] * y) * l, (ix[1] * x + iy[1] * y) * l, ((ix[2] - g[0]) * x + (iy[2] - g[1]) * y) * l, 0, 0, 0]; this.r = r }
  }
  v(x, y, s, e, hw) {
    if ((this.nv + 1) * SIZE > this.V.length) { const n = new Float32Array(this.V.length * 2); n.set(this.V); this.V = n }
    const V = this.V, q = this.q; let o = this.nv * SIZE
    V[o++] = x; V[o++] = y; V[o++] = q[0] * x + q[1] * y + q[2]; V[o++] = q[3] * x + q[4] * y + q[5]; V[o++] = this.r; V[o++] = this.globalAlpha; V[o++] = s; V[o++] = e; V[o] = hw
    return this.nv++
  }
  tri(a, b, c) {
    if (this.ni + 3 > this.I.length) { const n = new Uint32Array(this.I.length * 2); n.set(this.I); this.I = n }
    this.I[this.ni++] = a; this.I[this.ni++] = b; this.I[this.ni++] = c
  }

  // ---- shapes
  // walks round an outline, giving each corner the direction that points out of it
  corners(p, each) {
    const n = p.length / 2; let area = 0
    for (let i = 0; i < n; i++) { const j = (i + 1) % n; area += p[i * 2] * p[j * 2 + 1] - p[j * 2] * p[i * 2 + 1] }
    const w = area < 0 ? -1 : 1
    for (let i = 0; i < n; i++) {
      const a = ((i || n) - 1) * 2, b = i * 2, c = (i + 1) % n * 2
      let ax = p[b] - p[a], ay = p[b + 1] - p[a + 1], bx = p[c] - p[b], by = p[c + 1] - p[b + 1]; const la = Math.hypot(ax, ay) || 1, lb = Math.hypot(bx, by) || 1
      ax /= la; ay /= la; bx /= lb; by /= lb
      const mx = (ay + by) * w, my = -(ax + bx) * w, k = Math.min(3, 2 / Math.max(.2, mx * mx + my * my))
      each(p[b], p[b + 1], mx * k, my * k, i)
    }
  }
  fill(rule) {
    this.paint(this.fillStyle)
    if (rule === 'evenodd' && this.subs.length === 2) return this.ring(this.subs[0].p, this.subs[1].p)
    for (const { p } of this.subs) {
      const n = p.length / 2; if (n < 3) continue
      const o = this.nv
      this.corners(p, (x, y, nx, ny) => { this.v(x - nx * .5, y - ny * .5, 0, 0, .5); this.v(x + nx * .5, y + ny * .5, 1, 0, .5) })
      for (let i = 0, j = n - 1; i < j - 1; i++, j--) { this.tri(o + i * 2, o + i * 2 + 2, o + j * 2); if (i + 1 < j - 1) this.tri(o + i * 2 + 2, o + j * 2 - 2, o + j * 2) }
      for (let i = 0; i < n; i++) { const a = o + i * 2, b = o + (i + 1) % n * 2; this.tri(a, a + 1, b); this.tri(a + 1, b + 1, b) }
    }
  }
  fillRect(x, y, w, h) { this.beginPath(); this.moveTo(x, y); this.lineTo(x + w, y); this.lineTo(x + w, y + h); this.lineTo(x, y + h); this.closePath(); this.fill() }
  // the band between an outline and a window in it
  ring(P, Q) {
    let cx = 0, cy = 0; const m = Q.length / 2; for (let i = 0; i < m; i++) { cx += Q[i * 2] / m; cy += Q[i * 2 + 1] / m }
    const sort = p => { const o = []; for (let i = 0; i < p.length; i += 2) o.push([Math.atan2(p[i + 1] - cy, p[i] - cx), this.v(p[i], p[i + 1], 0, 0, .5)]); return o.sort((a, b) => a[0] - b[0]) }
    const A = sort(P), B = sort(Q); let i = 0, j = 0
    const T = 6.283185, ang = (o, n) => o[n % o.length][0] + (n >= o.length ? T : 0)
    while (i < A.length || j < B.length) {
      const a = A[i % A.length][1], b = B[j % B.length][1]
      if (j >= B.length || (i < A.length && ang(A, i + 1) < ang(B, j + 1))) { this.tri(a, A[++i % A.length][1], b) } else { this.tri(a, B[++j % B.length][1], b) }
    }
  }
  stroke() {
    const m = this.m, hw = this.lineWidth * Math.sqrt(Math.abs(m[0] * m[3] - m[1] * m[2])) / 2, r = hw + .5, round = this.lineCap === 'round'
    this.paint(this.strokeStyle)
    for (const { p, shut } of this.subs) {
      const n = p.length / 2
      if (n < 2) { if (round) { const a = this.v(p[0] - r, p[1] - r, -r, -r, hw); this.v(p[0] + r, p[1] - r, r, -r, hw); this.v(p[0] + r, p[1] + r, r, r, hw); this.v(p[0] - r, p[1] + r, -r, r, hw); this.tri(a, a + 1, a + 2); this.tri(a, a + 2, a + 3) } continue }
      const pair = (x, y, nx, ny, e = 0) => { const a = this.v(x + nx * r, y + ny * r, r, e, hw); this.v(x - nx * r, y - ny * r, -r, e, hw); return a }
      const join = (a, b) => { this.tri(a, a + 1, b); this.tri(a + 1, b + 1, b) }
      let last = -1, first = -1, px = 0, py = 0
      const segs = shut && n > 2 ? n : n - 1
      if (shut && n > 2) { const dx = p[0] - p[n * 2 - 2], dy = p[1] - p[n * 2 - 1], l = Math.hypot(dx, dy) || 1; px = dy / l; py = -dx / l }
      for (let i = 0; i < segs; i++) {
        const a = i * 2, b = (i + 1) % n * 2, dx = p[b] - p[a], dy = p[b + 1] - p[a + 1], l = Math.hypot(dx, dy) || 1, nx = dy / l, ny = -dx / l
        if (i === 0 && segs !== n) {                               // an open end
          if (round) { const c = pair(p[a] - dx / l * r, p[a + 1] - dy / l * r, nx, ny, -r); last = pair(p[a], p[a + 1], nx, ny); join(c, last) } else last = pair(p[a], p[a + 1], nx, ny)
        } else {
          const mx = px + nx, my = py + ny, q = mx * mx + my * my
          if (q > .72) { const at = pair(p[a], p[a + 1], mx * 2 / q, my * 2 / q); if (last >= 0) join(last, at); else first = at; last = at }
          else {                                                   // too sharp to mitre: end one line and start another
            const at = pair(p[a], p[a + 1], px, py), ex = pair(p[a] - py * r, p[a + 1] + px * r, px, py, r); if (last >= 0) join(last, at); else first = at; join(at, ex)
            const st = pair(p[a] - dx / l * r, p[a + 1] - dy / l * r, nx, ny, -r); last = pair(p[a], p[a + 1], nx, ny); join(st, last)
          }
        }
        if (i === segs - 1) {
          if (segs === n) join(last, first)
          else { const e = pair(p[b], p[b + 1], nx, ny); join(last, e); if (round) join(e, pair(p[b] + dx / l * r, p[b + 1] + dy / l * r, nx, ny, r)) }
        }
        px = nx; py = ny
      }
    }
  }
}
