// The four-step machine. One tray stays put; what stands over it changes with each step.
import { P, rrect, circle, on, turned, rng, smooth, clamp, lerp } from './iso.js'
import { T, mix, fade, solidMat, recordMat } from './theme.js'

const W = 165, TOP = -106, LEVELS = [330, 165, 0], HOLES = [[5, 17], [7, 11.5], [9, 8]]
const plate = rrect(-W, -W, 2 * W, 2 * W, 28), inset = rrect(-W + 11, -W + 11, 2 * W - 22, 2 * W - 22, 19)
const base = rrect(-W - 18, -W - 18, 2 * W + 36, 2 * W + 36, 34), bed = rrect(-W + 4, -W + 4, 2 * W - 8, 2 * W - 8, 20)
const SOURCES = [[-110, 108], [-86, -86], [108, -110]], SZ = 235

export function createTower() {
  const R = rng(5)
  const cells = []
  for (let i = 0; i < 5; i++) for (let j = 0; j < 5; j++) cells.push({ x: -132 + i * 56, y: -132 + j * 56, d: Math.hypot(i - 2, j - 2) / 2.83, n: (i + j) / 8, mx: (R() - .5) * 90, my: (R() - .5) * 90, a: (R() - .5) * 2.4, hop: R() })
  const caught = LEVELS.map((_, k) => Array.from({ length: [8, 7, 5][k] }, () => ({ x: (R() - .5) * 250, y: (R() - .5) * 250, a: R() * 1.5, s: R() * 6 })).sort((a, b) => a.x + a.y - b.x - b.y))
  const drops = Array.from({ length: 3 }, () => Array.from({ length: 6 }, () => ({ x: (R() - .5) * 230, y: (R() - .5) * 230, a: R() * 3, p: R() })).sort((a, b) => a.x + a.y - b.x - b.y))
  const holes = HOLES.map(([n, r], k) => { const st = (2 * W - 58) / (n - 1), o = []; for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) o.push(on.xy(circle(-W + 29 + i * st, -W + 29 + j * st, r, k === 2 ? 14 : 20), 0)); return o })

  const s = {
    src: [{ v: 0 }, { v: 0 }, { v: 0 }],                 // the three sources
    scr: [{ v: 0 }, { v: 0 }, { v: 0 }],                 // the three screens
    lit: 1, order: 1, flow: 0, sift: 0,
    cap: 0, land: 0, wave: 2,                            // the second set of records, and the ripple when it lands
    core: 0, rise: 0, beat: 0, bump: 0,
  }
  let rest = { k: 1, x: 0, y: 0 }, time = 0, anchors = []
  const at = (v, x, y, z) => { const p = P(x, y, z); return [p[0] * v.k + v.x, p[1] * v.k + v.y] }

  function grey(pen, x, y, z, r, a, alpha = 1, h = 12) {
    pen.c.globalAlpha = alpha; pen.solid('xy', turned(x, y, r, a), z, z + h, GREY, 1.1); pen.c.globalAlpha = 1
  }
  function trail(pen, x, y, z, len, color, alpha) {
    const a = P(x, y, z), b = P(x, y, z + len)
    pen.line([a, b], pen.lin(b[0], b[1], a[0], a[1] + .1, [[0, fade(color, 0)], [1, fade(color, alpha)]]), 2)
  }

  return {
    state: s,
    get anchors() { return anchors },
    resize(w, h) {
      const small = w < 560, k = clamp(Math.min((h - (small ? 100 : 150)) / 850, (w - (small ? 160 : 230)) / 640), .2, .9); rest = { k, x: w * (small ? .34 : .5), y: h / 2 + 88 * k - 10 }
    },
    view: () => rest,
    update(t, dt) { time += dt },

    draw(pen, t, v) {
      const c = pen.c
      c.save(); c.translate(0, s.bump * 5)
      pen.glow(0, 190, 360, 210, T.accent, .3 * s.lit)


      // tray
      pen.solid('xy', base, -140, -112, solidMat(0))
      const bm = solidMat(s.lit); pen.solid('xy', bed, -112, TOP, s.lit > .5 ? { ...bm, face: [[0, T.a1], [1, T.d1]] } : bm)

      // what is on it
      const flat = s.core * .62
      for (const q of cells) {
        const o = smooth(clamp(s.order * 1.7 - q.n * .7)), l = smooth(clamp(s.lit * 1.7 - q.d * .7)), w = clamp((s.wave * 1.6 - q.d) / .32)
        const pop = w > 0 && w < 1 ? Math.sin(w * Math.PI) : 0
        const x = q.x + 19 + q.mx * (1 - o), y = q.y + 19 + q.my * (1 - o), z = TOP + pop * 16
        if (o > .97) {
          const m = recordMat(l), beat = s.rise * Math.max(0, Math.sin(time * 3.4 - q.d * 3)) * 5
          pen.box(x - 19, y - 19, z + beat, 38, 38, 16 * (1 - flat), m, 1.1)
          if (s.cap > .01) {
            const p = smooth(clamp(s.land * 1.8 - q.d * .8)), h = lerp(150 + 8 * Math.sin(time * 1.6 + q.n * 5), 16, p * p)
            c.globalAlpha = s.cap
            if (p < .98) trail(pen, x, y, TOP + h, 60 * p, T.a3, p)
            pen.box(x - 19, y - 19, z + h, 38, 38, 16, CAP, 1.1); c.globalAlpha = 1
          }
        } else grey(pen, x, y, z + (1 - o) * q.hop * 10, 17, q.a * (1 - o), 1, 14)
      }
      if (s.wave < 1.2) { const e = clamp(s.wave), r = 60 + e * 260; pen.path(on.xy(rrect(-r, -r, 2 * r, 2 * r, r * .3), TOP + 6)).stroke(fade('#ffffff', .8 * (1 - e)), 5 * (1 - e) + 1) }

      // records falling through, level by level
      const levelOn = k => s.scr[k].v
      for (let i = 2; i >= 0; i--) {
        const hi = LEVELS[i] - 14, lo = (i === 2 ? TOP + 20 : LEVELS[i + 1] + 10)
        if (s.sift > .02) drops[i].forEach(d => {
          const f = (time * .62 + d.p) % 1, z = hi + (lo - hi) * f * f, al = s.sift * smooth(f * 6) * smooth((1 - f) * 7), clean = i === 2
          trail(pen, d.x, d.y, z + 22, 48 * f + 8, clean ? T.a2 : '#b9bcc6', .8 * al)
          if (clean) { c.globalAlpha = al; pen.box(d.x - 13, d.y - 13, z, 26, 26, 12, recordMat(1), 1); c.globalAlpha = 1 } else grey(pen, d.x, d.y, z, 13, d.a + f * 2, al, 11)
        })
        const g = levelOn(i)
        if (g > .01) {
          const side = 1 - g, dir = i % 2 ? 1 : -1, jig = s.sift * Math.sin(time * 26 + i * 2) * 1.3
          c.save(); const m = P(side * 520 * dir + jig, -side * 520 * dir - jig, LEVELS[i] + side * 40); c.translate(m[0], m[1]); c.globalAlpha = clamp(g * 1.6)
          const lit = i === 2, body = solidMat(0)
          pen.solid('xy', plate, -9, 5, lit ? { ...body, edge: T.a1, rim: T.a4 } : body)
          c.save(); c.translate(0, -5)
          pen.path(on.xy(inset, 0)).stroke(lit ? T.a1 : '#44464f', 1.1)
          c.beginPath(); for (const h of holes[i]) pen.path(h, true, false)
          pen.fill(lit ? T.accent : '#08080a').stroke(lit ? T.a2 : '#45464e', 1.1); c.restore()
          for (const q of caught[i]) { const hop = s.sift * Math.max(0, Math.sin(time * 9 + q.s)) * 5; pen.solid('xy', turned(q.x + jig * 2, q.y, [16, 14, 13][i], q.a + jig * .02), 5 + hop, 17 + hop, GREY, 1.1) }
          c.restore()
        }
      }

      // the three sources, pouring in
      SOURCES.forEach(([x, y], i) => {
        const g = s.src[i].v
        if (g < .01) return
        const lift = (1 - g) * 520, z = SZ + lift + 7 * Math.sin(time * 1.5 + i * 2), al = clamp(g * 1.5)
        if (s.flow > .02) for (let n = 0; n < 5; n++) {
          const f = (time * .5 + n / 5 + i * .13) % 1, h = lerp(z - 46, TOP + 16, f * f), a = s.flow * smooth(f * 7) * smooth((1 - f) * 8)
          trail(pen, x * (1 - f * .35), y * (1 - f * .35), h + 20, 46 * f + 8, '#c3c7d2', .7 * a); grey(pen, x * (1 - f * .35), y * (1 - f * .35), h, 13, n + f * 4, a, 11)
        }
        c.globalAlpha = al
        const m = { ...solidMat(0), rim: T.a4, edge: T.a1 }
        pen.solid('xy', rrect(x - 62, y - 62, 124, 124, 28), z - 40, z, m); pen.path(on.xy(rrect(x - 51, y - 51, 102, 102, 20), z)).stroke('#44464f', 1.1)
        glyph(pen, i, x, y, z, T.a3); c.globalAlpha = 1
      })

      // the model, drinking them up
      if (s.core > .01) {
        const g = s.core, z = 90 + (1 - g) * 300, b = 98, h = 196, al = clamp(g * 1.4)
        if (s.rise > .02) for (const q of cells) if (q.d < .45) {
          const f = (time * .55 + q.n * 1.7 + q.hop * .3) % 1, k = f * f * (3 - 2 * f), x = lerp(q.x + 19, (q.x + 19) * .42, k), y = lerp(q.y + 19, (q.y + 19) * .42, k), h1 = lerp(TOP + 8, z + 24, k), a = s.rise * smooth(f * 6) * smooth((1 - f) * 6), r = lerp(15, 8, k)
          trail(pen, x, y, h1 - 34, 34, T.a3, 0); c.globalAlpha = a; pen.box(x - r, y - r, h1, 2 * r, 2 * r, r, recordMat(1), 1); c.globalAlpha = 1
        }
        c.globalAlpha = al
        const p0 = P(0, 0, z + h / 2); pen.glow(p0[0], p0[1], 260, 240, T.accent, .28 * g)
        pen.line([P(-b, b, z), P(-b, -b, z), P(b, -b, z)], fade(T.a2, .7), 1.2).line([P(-b, -b, z), P(-b, -b, z + h)], fade(T.a2, .7), 1.2)
        const w = 44 + 5 * Math.sin(time * 3.4) * s.rise + s.beat * 8, cz = z + h / 2 - w + 4 * Math.sin(time * 1.3)
        pen.floor(0, 0, z + 2, 110, 110, T.a3, .75)
        pen.box(-w, -w, cz, 2 * w, 2 * w, 2 * w, CORE, 1.3)
        glass(pen, b, z, h); c.globalAlpha = 1
      }
      c.restore()

      const side = (r, z) => at(v, r, -r, z)
      anchors = [
        SOURCES.map(([x, y], i) => (i ? at(v, x + 62, y - 62, SZ) : at(v, x - 62, y + 62, SZ))), LEVELS.map(z => side(W, z)),
        [side(W + 18, TOP + 20)], [side(98, 188)],
      ]
    },
  }
}

export function glyph(pen, i, X, Y, z, color, k = 1.45) {
  const q = (sh, f = color) => pen.poly(on.xy(sh, z), f)
  if (i === 0) for (const n of [0, 1, 2]) q(rrect(X - 18 * k, Y + (-17 + n * 13) * k, 36 * k, 8 * k, 4, 3), n ? fade(color, 1 - n * .25) : color)
  if (i === 1) { pen.path(on.xy(circle(X, Y, 16 * k, 40), z)).stroke(color, 4.4 * k * .8); q(circle(X, Y, 6.5 * k, 24)) }
  if (i === 2) { q(rrect(X - 15 * k, Y - 18 * k, 30 * k, 36 * k, 6, 4)); q(rrect(X - 9 * k, Y - 8 * k, 18 * k, 5 * k, 2, 2), '#17181c'); q(rrect(X - 9 * k, Y + 2 * k, 12 * k, 5 * k, 2, 2), '#17181c') }
  if (i === 3) for (const n of [0, 1, 2, 3]) q(rrect(X + (-17 + (n % 2) * 19) * k, Y + (-17 + (n >> 1) * 19) * k, 15 * k, 15 * k, 4, 3))
}
export function glass(pen, b, z, h) {
  const A = [P(-b, b, z), P(b, b, z), P(b, b, z + h), P(-b, b, z + h)], B = [P(b, -b, z), P(b, b, z), P(b, b, z + h), P(b, -b, z + h)], U = [P(-b, -b, z + h), P(b, -b, z + h), P(b, b, z + h), P(-b, b, z + h)]
  pen.poly(A, pen.fit(A, [[0, fade(T.hot, .1)], [.5, fade(T.a2, .05)], [1, fade(T.a2, .08)]]), fade(T.a4, .7), 1.2)
  pen.poly(B, pen.fit(B, [[0, fade(T.hot, .1)], [1, fade(T.a2, .03)]]), fade(T.a4, .7), 1.2)
  pen.poly(U, pen.fit(U, [[0, fade('#ffffff', .14)], [1, fade(T.a2, .05)]], 'd'), fade('#ffffff', .8), 1.2)
  pen.poly([P(-b + b * .2, b, z + h), P(-b + b * .74, b, z + h), P(-b + b * .28, b, z), P(-b, b, z), P(-b, b, z + h * .18)], fade('#ffffff', .07))
}
const GREY = { side: '#17171b', face: [[0, '#3b3c44'], [1, '#232429']], edge: '#5f616b', rim: '#9598a3' }
const CAP = { top: T.a4, left: T.a2, right: T.a1, edge: '#ffffff' }
export const CORE = { top: [[0, T.a3], [1, T.a1]], left: [[0, T.a1], [1, T.accent]], right: [[0, T.accent], [1, T.d2]], edge: T.a4 }
