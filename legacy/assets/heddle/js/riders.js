// Values carried by the thread: messy where it folds, put right as they reach the flat.
import { clamp, smooth } from './iso.js'

const NOISE = 'abcdefghikmnorstuvxz0123456789/.-'
// changes one word into another, a letter at a time
export function morph(el, to, ms = 650) {
  const from = el.textContent, n = Math.max(from.length, to.length), t0 = performance.now(); clearInterval(el.morphing)
  if (from === to) return
  el.morphing = setInterval(() => {
    const f = (performance.now() - t0) / ms; let s = ''
    for (let i = 0; i < n; i++) { const k = f * 1.5 - i / n * .5; s += k >= 1 ? to[i] ?? '' : k > .35 && (to[i] ?? ' ') !== ' ' ? NOISE[Math.floor(Math.random() * NOISE.length)] : from[i] ?? '' }
    el.textContent = f >= 1 ? to : s; if (f >= 1) clearInterval(el.morphing)
  }, 60)
}

export function createRiders(box, silk, stage, records) {
  const LANES = [-250, 60, -80, 200, -180, 130, -300, -10, 260], BEFORE = 400, AFTER = 640
  const all = records.map(([raw, clean], i) => { const el = document.createElement('span'); el.className = 'rider'; el.textContent = raw; box.append(el); return { el, raw, clean, y: LANES[i % LANES.length], at: (i * .618 + .08) % 1, done: false } })
  return (dt, show) => {
    const v = silk.view(), few = stage.w < 700, now = silk.state.edge
    all.forEach((r, i) => {
      r.at += dt * .017; if (r.at >= 1) { r.at -= 1; r.done = false; clearInterval(r.el.morphing); r.el.textContent = r.raw; r.el.classList.remove('done') }
      const x = -BEFORE + r.at * (BEFORE + AFTER) + 40, d = x - now, a = show * smooth(r.at * 9) * smooth((1 - r.at) * 7)
      if (a < .01 || (few && i > 4)) { r.el.style.visibility = 'hidden'; return }
      const p = silk.at(x, r.y), q = silk.at(x + 60, r.y), l = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1, c = (q[0] - p[0]) / l, n = (q[1] - p[1]) / l, X = p[0] * v.k + v.x, Y = p[1] * v.k + v.y
      if (!r.done && d > -40) { r.done = true; r.el.classList.add('done'); stage.constructor.still ? (r.el.textContent = r.clean) : morph(r.el, r.clean) }
      r.el.style.visibility = 'visible'; r.el.style.opacity = clamp(a) * smooth((Y - 70) / 60)
      r.el.style.transform = `matrix(${c},${n},${-n},${c},${X + n * 10},${Y - c * 10})`
    })
  }
}
