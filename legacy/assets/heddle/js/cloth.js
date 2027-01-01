// The woven panel, and the name held in the threads at the foot of the page. Both are nothing but fine lines.
import { P, unP, smooth, clamp, lerp } from './iso.js'
import { T, fade } from './theme.js'

export function createCloth() {
  const G = 15, NX = 86, NY = 46, X0 = -NX * G / 2, Y0 = -NY * G / 2, s = { weave: 1 }, hand = { x: 0, y: 0, tx: 0, ty: 0, v: 0, tv: 0 }
  let time = 0, rest = { k: 1, x: 0, y: 0 }
  const z = (x, y) => { const a = (x - hand.x) / 120, b = (y - hand.y) / 120; return 30 * Math.sin(x * .0075 + y * .003 + time * .32) + 20 * Math.sin(y * .012 - x * .003 - time * .26) + (hand.v > .01 ? 34 * hand.v * Math.exp(-a * a - b * b) : 0) }
  return {
    state: s,
    resize(w, h) { const k = w < 700 ? .72 : clamp(w / 1200, .7, 1.4); rest = { k, x: w * (w < 700 ? .62 : .66), y: h * (w < 700 ? .34 : .44) } },
    view: () => rest,
    update(t, dt) { time += dt; const f = 1 - Math.exp(-dt * 3.2); for (const a of ['x', 'y', 'v']) hand[a] += (hand['t' + a] - hand[a]) * f; hand.tv *= Math.exp(-dt * .9) },
    hover(p) { const q = unP(p[0], p[1], 0); if (hand.v < .05) { hand.x = q[0]; hand.y = q[1] } hand.tx = q[0]; hand.ty = q[1]; hand.tv = 1 },
    draw(pen) {
      const c = pen.c, X1 = X0 + NX * G, Y1 = Y0 + NY * G, a = P(0, Y0), b = P(0, Y1), g0 = P(X0, 0), g1 = P(X1, 0)
      const run = (fx, fy, n) => { for (let j = 0; j <= n; j++) { const x = fx(j / n), y = fy(j / n), p = P(x, y, z(x, y)); j ? c.lineTo(p[0], p[1]) : c.moveTo(p[0], p[1]) } }
      // the long threads, then the ones that cross them
      c.beginPath()
      for (let j = 0; j <= NY; j++) { const e = smooth(clamp(s.weave * 2.4 - j / NY)), y = Y0 + j * G; if (e > .01) run(t => lerp(X0, lerp(X0, X1, e), t), () => y, 30) }
      pen.stroke(pen.lin(g0[0], g0[1], g1[0], g1[1], [[0, fade('#ffffff', 0)], [.3, fade('#ffffff', .52)], [.75, fade('#ffffff', .52)], [1, fade('#ffffff', 0)]]), 1)
      if (hand.v > .02) { const m = P(hand.x, hand.y); pen.spot(m[0], m[1], 240, '#ffffff', .8 * hand.v, 1.2) }
      // light running along the finished threads
      for (let i = 0; i < 14; i++) {
        const f = (i * .377 + time * (.05 + (i * 5 % 7) * .004)) % 1, y = Y0 + (4 + (i * 11) % (NY - 8)) * G, x = lerp(X0 + 120, X1 - 60, f), al = smooth(s.weave * 2 - 1) * smooth(f * 5) * smooth((1 - f) * 5); if (al < .02) continue
        const seg = [0, 1, 2, 3].map(n => P(x - 72 + n * 24, y, z(x - 72 + n * 24, y))); pen.line(seg, pen.lin(...seg[0], ...seg[3], [[0, fade('#ffffff', 0)], [1, fade('#ffffff', al)]]), 1.7)
      }
      c.beginPath()
      for (let i = 0; i <= NX; i++) { const e = smooth(clamp(s.weave * 2.5 - .5 - i / NX)), x = X0 + i * G; if (e > .01) run(() => x, t => lerp(Y0, lerp(Y0, Y1, e), t), 18) }
      pen.stroke(pen.lin(a[0], a[1], b[0], b[1], [[0, fade('#ffffff', 0)], [.3, fade('#ffffff', .2)], [.75, fade('#ffffff', .2)], [1, fade('#ffffff', 0)]]), 1)
    },
  }
}

export function createWordmark(name, font) {
  const s = { rise: 1 }, hand = { x: -999, tx: -999, v: 0, tv: 0 }
  let cols = [], W = 1, H = 1, top = 0, tall = 0, gap = 6, time = 0
  // read the name's shape a column at a time: where each thread runs behind a letter
  function read(w, h) {
    W = w; H = h; gap = clamp(w / 250, 3.6, 7)
    const m = document.createElement('canvas'), c = m.getContext('2d', { willReadFrequently: true }), size0 = 200
    c.font = `400 ${size0}px ${font}`; let b = c.measureText(name)
    const size = size0 * Math.min(w / (b.actualBoundingBoxLeft + b.actualBoundingBoxRight), h * .86 / Math.max(1, b.actualBoundingBoxAscent))
    m.width = w; c.font = `400 ${size}px ${font}`; b = c.measureText(name); tall = b.actualBoundingBoxAscent + b.actualBoundingBoxDescent; top = (h - tall) / 2; m.height = Math.ceil(tall) + 6
    c.font = `400 ${size}px ${font}`; c.fillText(name, b.actualBoundingBoxLeft, b.actualBoundingBoxAscent + 2)
    const d = c.getImageData(0, 0, m.width, m.height).data; cols = []
    for (let x = gap / 2; x < w; x += gap) {
      const runs = []; let a = -1; const px = Math.round(x)
      for (let y = 0; y <= m.height; y++) { const ink = px < w && y < m.height && d[(y * m.width + px) * 4 + 3] > 120; if (ink && a < 0) a = y; if (!ink && a >= 0) { if (y - a > 3) runs.push([a, y]); a = -1 } }
      cols.push({ x, runs })
    }
  }
  return {
    state: s, read: () => read(W, H), resize: read, view: () => ({ k: 1, x: 0, y: 0 }),
    update(t, dt) { time += dt; const f = 1 - Math.exp(-dt * 4); hand.x += (hand.tx - hand.x) * f; hand.v += (hand.tv - hand.v) * f; hand.tv *= Math.exp(-dt * 1.1) },
    hover(p) { if (hand.v < .05) hand.x = p[0]; hand.tx = p[0]; hand.tv = 1 },
    draw(pen) {
      const c = pen.c, amp = gap * .9
      const sway = (x, y) => { const d = (x - hand.x) / 120; return x + (amp * Math.sin(y * .012 + x * .006 + time * .5) * smooth(Math.abs(y - H / 2) / (H * .5)) + 16 * hand.v * Math.exp(-d * d) * Math.sin(y * .022 + time * 1.4)) }
      c.beginPath(); for (const o of cols) for (let y = 0, i = 0; y <= H; y += H / 14, i++) { const x = sway(o.x, y); i ? c.lineTo(x, y) : c.moveTo(x, y) }
      pen.stroke(pen.lin(0, 0, 0, H, [[0, fade(T.accent, 0)], [.3, fade(T.accent, .26)], [.7, fade(T.accent, .26)], [1, fade(T.accent, 0)]]), 1)
      c.beginPath()
      cols.forEach((o, i) => {
        const e = smooth(clamp(s.rise * 1.9 - i / cols.length * .9)); if (e < .01) return
        for (const [a, b] of o.runs) { const y1 = top + a, y2 = top + a + (b - a) * e, n = Math.max(1, Math.ceil((y2 - y1) / 18)); for (let q = 0; q <= n; q++) { const y = lerp(y1, y2, q / n), x = sway(o.x, y); q ? c.lineTo(x, y + .01) : c.moveTo(x, y) } }
      })
      pen.stroke(pen.lin(0, top, 0, top + tall, [[0, fade(T.hot, .85)], [1, fade(T.a1, .45)]]), 1.1)
      // a slow light passes through the name, and another follows the hand
      const band = (x, r, al, w) => al > .01 && pen.stroke(pen.lin(x - r, 0, x + r, 0, [[0, fade('#ffffff', 0)], [.5, fade('#ffffff', al)], [1, fade('#ffffff', 0)]]), w)
      band(((time * .11) % 1.5 - .25) * W, W * .16, .85 * clamp(s.rise * 4 - 3), 1.3); band(hand.x, 130, .9 * hand.v, 1.5)
    },
  }
}
