// The hero: a sheet of fine thread, folded like silk on one side and perfectly flat on the other.
import { P, unP, rrect, on, across, smooth, clamp } from './iso.js'
import { T, fade } from './theme.js'

const N = 88, HALF = 400, START = -1500, END = 1500

export function createSilk() {
  const s = { edge: 0, show: 1, calm: 1, light: 1 }        // edge: where the folds end; show: how far the thread has been drawn
  const hand = { x: 0, y: 0, tx: 0, ty: 0, v: 0, tv: 0 }
  const pulses = Array.from({ length: 16 }, (_, i) => ({ line: (i * 37 + 5) % N, at: (i * i * .377 + i * .191) % 1, speed: .036 + (i * 7 % 16) * .0021 }))
  let rest = { k: 1, x: 0, y: 0 }, time = 20

  const flat = x => smooth((x - s.edge + 420) / 420)
  function point(x, y) {
    const q = 1 - flat(x), u = x * .0031, v = y * .0042, t = time
    let z = 0, dy = 0
    if (q > 0) {
      z = q * (104 * Math.sin(u * 1.25 + v * 1.8 + t * .13 + 1.3 * Math.sin(v * 1.5 - u * .7 + t * .09)) + 40 * Math.sin(u * 2.6 - v * 2.1 - t * .11))
      dy = q * 58 * Math.sin(u * 1.7 + v * 2.3 + t * .1 + 2)
    }
    if (hand.v > .004) { const a = (x - hand.x) / 210, b = (y - hand.y) / 150; z += 40 * hand.v * Math.exp(-a * a - b * b) }
    return P(x, y + dy, z)
  }
  return {
    state: s, at: point,
    resize(w, h) { const k = w < 700 ? .62 : clamp(Math.max(w / 1440, h / 1000), .72, 1.7) * .92; rest = { k, x: w * (w < 700 ? .52 : .6), y: h * (w < 700 ? .33 : .4) } },
    view: () => rest,
    update(t, dt) { time += dt; const f = 1 - Math.exp(-dt * 3.2); for (const a of ['x', 'y', 'v']) hand[a] += (hand['t' + a] - hand[a]) * f; hand.tv *= Math.exp(-dt * .9) },
    hover(p) { const q = unP(p[0], p[1], 0); if (hand.v < .05) { hand.x = q[0]; hand.y = q[1] } hand.tx = q[0]; hand.ty = q[1]; hand.tv = 1 },
    draw(pen, t, v) {
      const c = pen.c, lo = Math.max(START, -v.x / v.k / .866 - HALF - 160), hi = Math.min(END, (v.w - v.x) / v.k / .866 + HALF + 160), front = lo + (hi - lo) * s.show
      if (front <= lo + 1) return
      pen.floor(s.edge + 420, 0, -4, 720, 520, T.accent, .3 * s.light)
      const a = P(START, 0), b = P(END, 0), g = across(a, b), at = x => (x - START) / (END - START), e = clamp(at(s.edge), .12, .8)
      const ink = pen.lin(g[0], g[1], g[2], g[3], [[0, fade('#aeb2c0', 0)], [.13, fade('#aeb2c0', .14)], [e - .1, fade('#d3d7e4', .6)], [e + .04, fade(T.a3, .74)], [Math.min(.95, e + .22), fade(T.accent, .8)], [1, fade(T.accent, .2)]])
      const n = Math.ceil((front - lo) / 14)
      c.beginPath()
      for (let i = 0; i < N; i++) {
        const y = -HALF + i * 2 * HALF / (N - 1)
        for (let j = 0; j <= n; j++) { const p = point(lo + (front - lo) * j / n, y); j ? c.lineTo(p[0], p[1]) : c.moveTo(p[0], p[1]) }
      }
      pen.stroke(ink, 1.05 / v.k * Math.max(1, v.k * .92))
      if (hand.v > .02) { const m = P(hand.x, hand.y); pen.spot(m[0], m[1], 230, '#ffffff', .75 * hand.v * s.light, 1.2) }
      // light running down the finished side
      for (const q of pulses) {
        const f = (q.at + time * q.speed) % 1, x = s.edge + 20 + f * 900, al = s.light * smooth(f * 6) * smooth((1 - f) * 3)
        if (al < .02 || x > front) continue
        const y = -HALF + q.line * 2 * HALF / (N - 1), m = point(x, y), o = point(x - 60, y)
        pen.line([o, m], pen.lin(o[0], o[1], m[0], m[1], [[0, fade('#ffffff', 0)], [1, fade('#ffffff', .95 * al)]]), 1.5)
      }
    },
  }
}
