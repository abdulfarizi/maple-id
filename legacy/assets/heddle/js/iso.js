// The isometric drawing kit. Every illustration is drawn with it, in one shared projection:
// x runs down to the right, y down to the left, z straight up.
import { T, fade } from './theme.js'
import { Ink } from './gl.js'

const C = Math.cos(Math.PI / 6), S = .5
export const P = (x, y, z = 0) => [(x - y) * C, (x + y) * S - z]
// from a point on the drawing back to x and y on the level z
export const unP = (sx, sy, z = 0) => { const a = sx / C, b = (sy + z) / S; return [(a + b) / 2, (b - a) / 2] }
export const clamp = (t, a = 0, b = 1) => (t < a ? a : t > b ? b : t)
export const lerp = (a, b, t) => a + (b - a) * t
export const smooth = t => { t = clamp(t); return t * t * (3 - 2 * t) }
export const rng = s => () => { s |= 0; s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296 }

export function rrect(u, v, w, h, r = 0, n = 6) {
  if (!r) return [[u, v], [u + w, v], [u + w, v + h], [u, v + h]]
  const o = []
  for (const [cx, cy, a] of [[u + w - r, v + r, -90], [u + w - r, v + h - r, 0], [u + r, v + h - r, 90], [u + r, v + r, 180]])
    for (let i = 0; i <= n; i++) { const t = (a + 90 * i / n) * Math.PI / 180; o.push([cx + r * Math.cos(t), cy + r * Math.sin(t)]) }
  return o
}
export const circle = (u, v, r, n = 48) => Array.from({ length: n }, (_, i) => [u + r * Math.cos(i / n * 6.2832), v + r * Math.sin(i / n * 6.2832)])
export const turned = (x, y, r, a) => { const c = Math.cos(a), s = Math.sin(a); return rrect(-r, -r, 2 * r, 2 * r, r * .22, 2).map(([u, v]) => [x + u * c - v * s, y + u * s + v * c]) }

// a flat shape in one of the three planes; k is the level it sits at
export const on = {
  xy: (s, k) => s.map(p => P(p[0], p[1], k)),
  yz: (s, k) => s.map(p => P(k, p[0], p[1])),
  xz: (s, k) => s.map(p => P(p[0], k, p[1])),
}

// a gradient line square to the y direction, between two points
export function across(a, b) {
  const d = P(0, 1, 0), l = Math.hypot(...d), u = [d[0] / l, d[1] / l], v = [b[0] - a[0], b[1] - a[1]], k = v[0] * u[0] + v[1] * u[1]
  return [a[0], a[1], a[0] + v[0] - k * u[0], a[1] + v[1] - k * u[1]]
}

function hull(p) {
  p = p.slice().sort((a, b) => a[0] - b[0] || a[1] - b[1])
  const x = (o, a, b) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
  const half = q => { const r = []; for (const c of q) { while (r.length > 1 && x(r[r.length - 2], r[r.length - 1], c) <= 0) r.pop(); r.push(c) } r.pop(); return r }
  const up = half(p); return up.concat(half(p.reverse()))
}

export class Pen {
  constructor(ctx) { this.c = ctx }

  path(pts, close = true, fresh = true) {
    const c = this.c
    if (fresh) c.beginPath()
    for (let i = 0; i < pts.length; i++) i ? c.lineTo(pts[i][0], pts[i][1]) : c.moveTo(pts[i][0], pts[i][1])
    if (close) c.closePath()
    return this
  }
  fill(f, rule) { this.c.fillStyle = f; this.c.fill(rule || 'nonzero'); return this }
  stroke(s, w = 1.3) { this.c.strokeStyle = s; this.c.lineWidth = w; this.c.stroke(); return this }
  poly(pts, f, s, w) { this.path(pts); if (f) this.fill(f); if (s) this.stroke(s, w); return this }
  line(pts, s, w) { return this.path(pts, false).stroke(s, w) }

  lin(x0, y0, x1, y1, stops) { const g = this.c.createLinearGradient(x0, y0, x1, y1); for (const [o, c] of stops) g.addColorStop(o, c); return g }
  // a gradient fitted to a shape: 'x', 'y' or 'd' (corner to corner)
  fit(pts, stops, dir = 'y') {
    if (typeof stops === 'string') return stops
    let a = 1e9, b = 1e9, c = -1e9, d = -1e9
    for (const [x, y] of pts) { if (x < a) a = x; if (x > c) c = x; if (y < b) b = y; if (y > d) d = y }
    return this.lin(a, b, dir === 'y' ? a : c, dir === 'x' ? b : d, stops)
  }

  // soft light, as an ellipse on the page
  glow(x, y, rx, ry, color, alpha) {
    if (alpha <= .004) return this
    const c = this.c; c.save(); c.translate(x, y); c.scale(rx, ry)
    const g = c.createRadialGradient(0, 0, 0, 0, 0, 1)
    g.addColorStop(0, fade(color, alpha)); g.addColorStop(.3, fade(color, alpha * .62)); g.addColorStop(.6, fade(color, alpha * .22)); g.addColorStop(1, fade(color, 0))
    c.fillStyle = g; c.fillRect(-1, -1, 2, 2); c.restore(); return this
  }
  // the same, lying on the floor at a level
  floor(x, y, z, rx, ry, color, alpha) {
    const c = this.c; c.save(); c.transform(C, S, -C, S, 0, -z); this.glow(x, y, rx, ry, color, alpha); c.restore(); return this
  }

  // a solid with any convex outline, pushed from level a to level b (b faces you)
  solid(plane, shape, a, b, m, w = 1.3) {
    const front = on[plane](shape, b), h = hull(on[plane](shape, a).concat(front))
    this.poly(h, this.fit(h, m.side, plane === 'xy' ? 'x' : 'y'), m.edge, w)
    this.poly(front, this.fit(front, m.face, 'd'), m.rim || m.edge, w)
    return front
  }
  // a square-edged box, each face its own shade
  box(x, y, z, w, d, h, m, lw = 1) {
    const X = x + w, Y = y + d, H = z + h
    const b = P(X, y, H), c = P(X, Y, H), e = P(x, Y, H), f = P(x, Y, z), g = P(X, Y, z), i = P(X, y, z)
    const L = [e, c, g, f], R = [c, b, i, g]
    this.poly(L, this.fit(L, m.left), m.edge, lw).poly(R, this.fit(R, m.right), m.edge, lw)
    const U = [P(x, y, H), b, c, e]
    this.poly(U, this.fit(U, m.top, 'd'), m.edge, lw)
  }
  // a floor of fine dots, fading outwards
  dots(z, R, gap, color, alpha) {
    if (alpha < .01) return this
    const c = this.c, m = P(0, 0, z), g = c.createRadialGradient(m[0], m[1], 0, m[0], m[1], R)
    g.addColorStop(0, fade(color, alpha)); g.addColorStop(.45, fade(color, alpha * .7)); g.addColorStop(1, fade(color, 0))
    c.beginPath(); for (let x = -R; x <= R; x += gap) for (let y = -R; y <= R; y += gap) { const p = P(x, y, z); if (Math.hypot(p[0] - m[0], p[1] - m[1]) < R) { c.moveTo(p[0] - .9, p[1]); c.lineTo(p[0] + .9, p[1]) } }
    return this.stroke(g, 1.8)
  }
  // draws the current path again, lit only around one point
  spot(x, y, r, color, alpha, w) {
    if (alpha < .01) return this
    const g = this.c.createRadialGradient(x, y, 0, x, y, r); g.addColorStop(0, fade(color, alpha)); g.addColorStop(.5, fade(color, alpha * .35)); g.addColorStop(1, fade(color, 0)); return this.stroke(g, w)
  }
  dot(x, y, r, f) { const c = this.c; c.beginPath(); c.arc(x, y, r, 0, 6.2832); c.fillStyle = f; c.fill(); return this }
}

// A canvas that keeps itself sharp, knows when it is on screen, and is drawn only then.
let shared
const stages = new Set()
const eye = 'IntersectionObserver' in window && new IntersectionObserver(es => es.forEach(e => { const s = e.target.stage; s.seen = e.isIntersecting; if (s.seen) s.dirty = true }), { rootMargin: '80px' })
const box = new ResizeObserver(es => es.forEach(e => e.target.stage.size()))

export class Stage {
  constructor(canvas, scene, big = false) {
    this.el = canvas; this.scene = scene; this.budget = 6.4e6
    // big scenes draw straight to the page; the cards share one drawing surface between them
    this.ink = big ? Ink.make(canvas) : (shared ??= Ink.make(document.createElement('canvas'))); this.flat = this.ink && big ? null : canvas.getContext('2d')
    this.pen = new Pen(this.ink || this.flat); if (big && this.ink) this.ink.onback = () => { this.dirty = true; if (Stage.still) this.draw(0, 0) }
    this.seen = !eye; this.on = true; this.dirty = true; this.w = this.h = 0
    canvas.stage = this; stages.add(this); this.size(); eye && eye.observe(canvas); box.observe(canvas)
  }
  size() {
    const w = this.el.clientWidth, h = this.el.clientHeight
    if (!w || !h) return
    const want = Math.min(window.devicePixelRatio || 1, 2)
    this.dpr = Math.min(want, Math.max(1, Math.sqrt(this.budget / (w * h))))
    this.w = w; this.h = h; this.el.width = Math.round(w * this.dpr); this.el.height = Math.round(h * this.dpr)
    this.scene.resize?.(w, h); this.dirty = true
    if (Stage.still) this.draw(0, 0)
  }
  draw(t, dt) {
    if (!this.w) return
    const c = this.pen.c, d = this.dpr, pw = this.el.width, ph = this.el.height, ink = this.ink
    this.scene.update?.(t, dt)
    if (ink) { if (this.flat && (ink.canvas.width < pw || ink.canvas.height < ph)) { ink.canvas.width = Math.max(pw, ink.canvas.width); ink.canvas.height = Math.max(ph, ink.canvas.height) } ink.begin(pw, ph) }
    if (this.flat) { this.flat.setTransform(1, 0, 0, 1, 0, 0); this.flat.clearRect(0, 0, pw, ph) }
    const v = this.scene.view(this.w, this.h)
    c.setTransform(v.k * d, 0, 0, v.k * d, v.x * d, v.y * d)
    c.lineJoin = 'round'; c.lineCap = 'round'
    this.scene.draw(this.pen, t, { ...v, w: this.w, h: this.h, dpr: d })
    if (ink) { ink.end(); if (this.flat) this.flat.drawImage(ink.canvas, 0, ink.canvas.height - ph, pw, ph, 0, 0, pw, ph) }
    this.dirty = false
  }
  // where a page point falls on the drawing
  local(e) { const r = this.el.getBoundingClientRect(), v = this.scene.view(this.w, this.h); return [(e.clientX - r.left - v.x) / v.k, (e.clientY - r.top - v.y) / v.k] }
}
Stage.still = false
// Keeps the page smooth: if frames run long for a while, the drawings give up some sharpness.
let slow = 0, cheap = 1
Stage.tick = (t, ms) => {
  const dt = Math.min(ms / 1000, .05)
  slow = Math.max(0, slow + (ms > 21 && ms < 200 ? 1 : -1.5))
  if (slow > 45 && cheap > .3) { slow = 0; cheap *= .66; for (const s of stages) { const was = s.dpr; s.budget = 6.4e6 * cheap; s.size(); if (s.dpr === was) continue } }
  for (const s of stages) if (s.seen && s.on) s.draw(t, dt)
}
Stage.all = stages
