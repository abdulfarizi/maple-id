// The five feature illustrations. Each has a state that main.js animates, and a draw().
import { P, unP, rrect, circle, on, smooth, clamp, lerp } from './iso.js'
import { T, mix, fade, solidMat, recordMat } from './theme.js'
import { glyph, glass, CORE } from './tower.js'

// keeps a drawing of a given size centred and as large as its card allows
const QUIET = .66
const fitView = (dw, dh, ox, oy, k, max = 1.9) => (w, h) => { const f = Math.min(w / dw, h / dh, max) * QUIET; return { k: k * f, x: w / 2 + (ox - dw / 2) * f, y: h / 2 + (oy - dh / 2) * f } }

// Four copies of one record slide together into one
export function createMerge() {
  const S = 112, side = h => [h / 2 / .866, -h / 2 / .866], AT = [-372, -262, -168, -88], SHADE = [.32, .52, .74, .96], LINES = [[30, 60, 40], [44, 84, 30], [20, 50, 70], [38, 72, 52]]
  const s = { copies: [0, 1, 2, 3].map(() => ({ x: 0, a: 1 })), fill: 1, press: 0, flash: 0 }
  let time = 0, narrow = false
  const wide = fitView(869, 400, 500, 220, .76), small = fitView(700, 400, 398, 220, .84)
  return {
    state: s, update(t, dt) { time += dt }, resize(w) { narrow = w < 620 },
    view: (w, h) => (narrow ? small(w, h) : wide(w, h)),
    draw(pen) {
      const c = pen.c, [X, Y] = side(170)
      pen.dots(-46, 460, 40, '#aeb4c8', .26)
      pen.glow(196, 30, 250 + 90 * s.flash, 150 + 50 * s.flash, T.accent, .08 + .24 * s.fill + .12 * s.flash)
      const x = X - 70, y = Y - 70
      const copies = when => s.copies.forEach((o, i) => {
        if ((o.x > .55) !== when || o.a < .01) return
        const [cx, cy] = side(lerp(AT[i], 170, o.x)), a = cx - S / 2, b = cy - S / 2
        c.save(); c.globalAlpha = SHADE[i] * o.a
        pen.box(a, b, 0, S, S, S, GHOST, 1.4)
        fields(pen, a, b, S, 0, '#8D9099', LINES[i], .8, 1)
        for (const [m, n, k] of CORNERS) { const p = P(a + m * S, b + n * S, k * S); pen.dot(p[0], p[1], 3.4, '#a9acb8') }
        c.restore()
      })
      copies(false)
      c.save(); c.translate(0, s.press * 8)
      pen.solid('xy', rrect(x - 46, y - 46, 232, 232, 34), -44, -18, solidMat(0))
      pen.solid('xy', rrect(x - 22, y - 22, 184, 184, 22), -18, -10, solidMat(.15 + .85 * s.fill))
      pen.floor(x + 70, y + 70, -9, 130, 130, T.a4, .35 * s.fill)
      copies(true)
      if (s.fill > .01) {
        const g = s.press * 9, h = 140 * s.fill - g, w = 140 + g
        pen.box(x - g / 2, y - g / 2, -4, w, w, h, CORE, 1.4)
        c.save(); c.globalAlpha = smooth((s.fill - .7) / .3); fields(pen, x, y, 140, -4 - g * .6, '#ffffff', [56, 100, 70, 38], 1, 1.25); c.restore()
        if (s.flash > .01) { c.globalAlpha = s.flash * .35; pen.box(x - g / 2, y - g / 2, -4, w, w, h, WHITE, 2); c.globalAlpha = 1 }
      }
      c.restore()
    },
  }
}
const CORNERS = [[0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1], [0, 1, 0], [1, 1, 0], [1, 0, 0]]
const GHOST = { top: '#18181c', left: [[0, '#151518'], [1, '#0e0e11']], right: [[0, '#111114'], [1, '#0b0b0d']], edge: '#70727d' }
const WHITE = { top: '#ffffff', left: '#ffffff', right: '#ffffff', edge: '#ffffff' }
function fields(pen, x, y, d, z, color, w, alpha, k) {
  const q = (u, v, a, h) => pen.poly(on.xz(rrect(x + u * k, z + v * k, a, h * k, h * k / 2, 4), y + d), fade(color, alpha))
  q(14, 66, 30 * k, 30); q(54, 84, w[0], 10); q(54, 68, w[3] ?? w[0] * .7, 9); q(14, 40, w[1], 9); q(14, 22, w[2], 9)
}

// A stack of discs with one version drawn out
export function createVersions() {
  const s = { discs: Array.from({ length: 8 }, (_, i) => ({ out: i === 4 ? 1 : 0 })) }, r = 112, full = circle(0, 0, r, 52), rings = [circle(0, 0, r - 11, 48), circle(0, 0, 78, 40), circle(0, 0, 60, 36)], hub = circle(0, 0, 30, 36), pin = circle(0, 0, 11, 24)
  let time = 0
  return {
    state: s, update(t, dt) { time += dt }, view: fitView(427, 400, 250, 216, .84),
    draw(pen) {
      const c = pen.c, most = Math.max(...s.discs.map(d => d.out)); pen.dots(-86, 330, 36, '#aeb4c8', .3); pen.glow(-60 * most, 40, 210, 150, T.accent, .06 + .24 * most)
      for (let k = 0; k < 8; k++) {
        const o = s.discs[k].out, l = clamp(o * 1.5), me = o > .02, z = -70 + k * 25, p = P(0, o * 104, z)
        c.save(); c.translate(p[0], p[1])
        pen.solid('xy', full, 0, 15, solidMat(l)); c.translate(0, -15)
        pen.path(on.xy(rings[0], 0)).stroke(mix('#44464f', T.a3, l), 1.1)
        if (k === 7 || me) {
          pen.path(on.xy(rings[1], 0)).stroke(mix('#33353c', T.a3, l), 1.1); pen.path(on.xy(rings[2], 0)).stroke(mix('#33353c', T.a3, l), 1.1)
          pen.poly(on.xy(hub, 0), mix('#1b1c21', T.hot, l), mix('#8D9099', '#ffffff', l), 1.3); pen.poly(on.xy(pin, 0), mix('#050506', T.d1, l))
          // a glint that turns with it
          if (l > .05) for (const h of [0, 3.14]) { const a = time * .9 + h, arc = []; for (let i = 0; i <= 10; i++) arc.push(P(90 * Math.cos(a + i * .06), 90 * Math.sin(a + i * .06))); pen.line(arc, fade('#ffffff', .75 * l), 3.4) }
        }
        c.restore()
        if (!me) for (let t = 0; t < 3; t++) { const a = (62 + t * 7) * Math.PI / 180, q = P(r * Math.cos(a), r * Math.sin(a), z + 7.5); pen.dot(q[0], q[1], 2.2, t <= k % 3 ? '#a4a7b2' : '#3a3b43') }
      }
    },
  }
}

const FAR = []
for (let i = -3; i <= 3; i++) for (let j = -3; j <= 3; j++) if (Math.abs(i) + Math.abs(j) > 1 && Math.abs(i + j) < 3) FAR.push([i, j])
const DIM = { side: '#0e0e11', face: '#111114', edge: '#2c2d33', rim: '#3a3b43' }

// Sources plugged into one hub
export function createSources() {
  const M = [[-206, -34], [-34, -206], [138, -34], [-34, 138]], s = { plug: M.map(() => ({ v: 1 })), hub: 1, hot: 1 }
  let time = 0
  const Zc = -34
  const cable = (pen, a, b, on_, t, k) => {
    const A = P(a[0], a[1], Zc), B = P(b[0], b[1], Zc), Q = [lerp(A[0], B[0], t), lerp(A[1], B[1], t)], seg = [A, Q]
    if (t < .02) return
    pen.line(seg, '#08080a', 15).line(seg, mix('#4a4c55', T.accent, on_), 11).line(seg, mix('#8D9099', T.a3, on_), 3)
    if (t > .98 && on_ > .5) for (let n = 0; n < 2; n++) { const f = (time * .7 + n / 2 + k * .27) % 1, x = lerp(A[0], B[0], f), y = lerp(A[1], B[1], f); pen.line([[x, y], [lerp(A[0], B[0], Math.min(1, f + .16)), lerp(A[1], B[1], Math.min(1, f + .16))]], fade('#ffffff', smooth(f * 5) * smooth((1 - f) * 5)), 5) }
  }
  return {
    state: s, update(t, dt) { time += dt }, view: fitView(427, 400, 213, 206, 1.06),
    draw(pen) {
      const c = pen.c
      // more places to plug in, out in the dark
      for (const [i, j] of FAR) { const d = Math.hypot(i, j), a = clamp(1.25 - d * .34) * (.75 + .25 * Math.sin(time * .8 + i * 2 + j * 3)); if (a < .03) continue; c.globalAlpha = a * .8; pen.solid('xy', rrect(i * 172 - 34, j * 172 - 34, 68, 68, 16), -52, -30, DIM); c.globalAlpha = 1 }
      pen.glow(0, 10, 210, 150, T.accent, .26 * s.hub)
      const lit = [1, 1, 1, 1]
      const mod = i => {
        const g = s.plug[i].v, [x, y] = M[i], far = (1 - g) * 90, dx = Math.sign(x + 34) * far, dy = Math.sign(y + 34) * far
        c.save(); c.globalAlpha = clamp(g * 1.6); const z = -52 + 3 * Math.sin(time * 1.4 + i * 1.7)
        pen.solid('xy', rrect(x + dx, y + dy, 68, 68, 16), z, z + 30, { ...solidMat(0), edge: mix('#5b5d67', T.a1, g * lit[i]), rim: mix('#a4a7b2', T.a4, g * lit[i]) })
        glyph(pen, [0, 1, 3, 2][i], x + dx + 34, y + dy + 34, z + 30, mix('#8D9099', T.a3, g * lit[i]), 1); c.restore()
      }
      const arm = (i, k) => { const t = clamp((s.plug[i].v - .35) / .65), o = [[[-146, k], [-52, k]], [[k, -146], [k, -52]], [[146, k], [66, k]], [[k, 146], [k, 66]]][i]; cable(pen, o[0], o[1], 1, t, i + k / 16) }
      for (const k of [-16, 16]) { arm(0, k); arm(1, k) }
      mod(0); mod(1)
      pen.floor(0, 0, -52, 130, 130, T.accent, .9 * s.hub)
      const h = (s.hub - 1) * 16
      pen.solid('xy', rrect(-60, -60, 120, 120, 26), -56, -24, solidMat(0)); pen.solid('xy', rrect(-49, -49, 98, 98, 20), -24, -14 + h * .5, solidMat(0)); pen.solid('xy', rrect(-38, -38, 76, 76, 15), -14 + h * .5, 2 + h, solidMat(clamp(s.hub)))
      ;[-18, -6, 6, 18].forEach((k, i) => { const l = 22 * (.62 + .38 * Math.sin(time * 4 + i * 1.3)); pen.poly(on.xy(rrect(k - 2.2, -l, 4.4, 2 * l, 2.2, 3), 2 + h), fade('#ffffff', clamp(s.hub))) })
      for (const k of [-16, 16]) { arm(2, k); arm(3, k) }
      mod(2); mod(3)
    },
  }
}

// A record under glass
export function createVault() {
  const s = { lift: 0, lock: 1, lit: 1, press: 0 }
  let time = 0
  return {
    state: s, update(t, dt) { time += dt }, view: fitView(427, 400, 213, 216, .74),
    draw(pen) {
      const c = pen.c, b = 70, h = 170
      pen.dots(-98, 360, 38, '#aeb4c8', .3)
      pen.glow(0, 20, 220, 190, T.accent, .1 + .18 * s.lit)
      c.save(); c.translate(0, s.press * 7)
      for (const [w, z, e, r] of [[136, -96, 24, 26], [112, -72, 18, 22], [88, -54, 14, 18]]) {
        pen.solid('xy', rrect(-w, -w, 2 * w, 2 * w, r), z, z + e, solidMat(0))
        if (w === 136) for (let j = 0; j < 9; j++) {      // lamps that run round once it is locked
          const p = (time * 5) % 26, l = i => s.lock * Math.max(0, 1 - Math.abs(((i - p + 39) % 26) - 13) / 4.5)
          pen.poly(on.xy(rrect(-118 + j * 28, 120, 12, 6, 3, 3), z + e), mix('#4a4c55', T.a3, l(j))); pen.poly(on.xy(rrect(120, -118 + j * 28, 6, 12, 3, 3), z + e), mix('#4a4c55', T.a3, l(17 - j)))
        }
      }
      pen.floor(0, 0, -39, 78, 78, T.a2, .9)
      const up = s.lift * 120, z = -40 + up
      if (up < 118) { c.globalAlpha = 1 - s.lift; pen.line([P(-b, b, z), P(-b, -b, z), P(b, -b, z)], fade(T.a2, .7), 1.2).line([P(-b, -b, z), P(-b, -b, z + h)], fade(T.a2, .7), 1.2); c.globalAlpha = 1 }
      pen.box(-34, -34, -2 + 7 * Math.sin(time * 1.5), 68, 68, 68, CORE, 1.3)
      c.globalAlpha = clamp(1 - s.lift * 1.05)
      glass(pen, b, z, h)
      const k = clamp(s.lock)
      pen.solid('xz', rrect(-19, z + 14, 38, 38, 10), b, b + 7 + (1 - k) * 16, { side: mix('#6b6e79', T.a2, k), face: [[0, mix('#c3c7d2', '#ffffff', k)], [1, mix('#8D9099', T.a4, k)]], edge: '#ffffff' }, 1)
      const f = b + 7 + (1 - k) * 16, ink = mix('#17181c', T.d1, k), a = (1 - k) * 1.5708, key = rrect(-2.6, -16, 5.2, 16, 2, 2).map(([u, v]) => [u * Math.cos(a) - v * Math.sin(a), z + 36 + u * Math.sin(a) + v * Math.cos(a)])
      pen.poly(on.xz(circle(0, z + 37, 5.5, 20), f), ink).poly(on.xz(key, f), ink)
      c.globalAlpha = 1; c.restore()
    },
  }
}

// New rows, arriving
export function createLive() {
  const N = 9, G = 25, O = -N * G / 2, s = { grow: 1, amp: 1 }, bump = { x: 0, y: 0, v: 0 }
  let time = 1.2
  return {
    state: s, bump, update(t, dt) { time += dt; bump.v *= Math.exp(-dt * 1.6) }, view: fitView(427, 400, 213, 236, .86),
    hover(p) { const q = unP(p[0], p[1], 0); bump.x = q[0]; bump.y = q[1]; bump.v = 1 },
    draw(pen) {
      pen.dots(-48, 340, 36, '#aeb4c8', .3)
      pen.glow(20, 20, 220, 170, T.accent, .24)
      pen.solid('xy', rrect(O - 16, O - 16, N * G + 30, N * G + 30, 22), -46, -24, solidMat(0))
      const ridge = 3.4 + 2.6 * Math.sin(time * .55), ridge2 = 4.4 + 3.4 * Math.sin(time * .38 + 2)
      for (let i = 0; i < N; i++) for (let j = 0; j < N; j++) {
        const x = O + i * G, y = O + j * G, a = (i - j * .55 - ridge + 2.4) / 1.6, b = (j - i * .3 - ridge2) / 1.3, m = Math.hypot(x + 9 - bump.x, y + 9 - bump.y) / 46
        const e = Math.exp(-a * a) * (.62 + .38 * Math.sin(j * 1.15 + time * 1.7)) + .34 * Math.exp(-b * b) * (.5 + .5 * Math.sin(i * 1.4 - time * 2)) + bump.v * .8 * Math.exp(-m * m)
        const g = smooth(clamp(s.grow * 1.9 - (i + j) / 16 * .9)), h = (9 + 8 * Math.abs(Math.sin(i * 2.1 + j * 3.7)) + 112 * s.amp * Math.min(e, 1.15)) * g
        if (h > .6) pen.box(x, y, -24, 19, 19, h, bar(h / 116), 1)
      }
    },
  }
}
const bars = new Map()
function bar(t) {
  const l = Math.round(smooth((t - .3) / .32) * 16) / 16, u = Math.round(smooth((t - .55) / .4) * 8) / 8, key = l + '/' + u
  if (!bars.has(key)) bars.set(key, { top: mix(mixHex('#232429', T.a1, l), T.a3, u), left: [[0, mix(mixHex('#18181c', T.accent, l), T.a1, u)], [1, mix('#121215', T.d3, l)]], right: [[0, mix('#191a1f', T.accent, l)], [1, mix('#0d0d10', T.d3, l)]], edge: mix(mixHex('#474851', T.a1, l), T.a3, u) })
  return bars.get(key)
}
function mixHex(a, b, t) { const p = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16)), x = p(a), y = p(b); return '#' + x.map((n, i) => Math.round(n + (y[i] - n) * t).toString(16).padStart(2, '0')).join('') }
