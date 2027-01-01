// Colours for the illustrations, all worked out from the three in config.js.
import { CONFIG } from '../config.js'

const cache = new Map()
const parse = h => { h = h.replace('#', ''); if (h.length === 3) h = [...h].map(c => c + c).join(''); return [0, 2, 4].map(i => parseInt(h.slice(i, i + 2), 16)) }
const rgb = c => (Array.isArray(c) ? c : c[0] === '#' ? parse(c) : c.slice(c.indexOf('(') + 1, -1).split(',').slice(0, 3).map(Number))
const clamp = t => (t < 0 ? 0 : t > 1 ? 1 : t)

// a towards b by t, at opacity a
export function mix(a, b, t = 0, alpha = 1) {
  t = Math.round(clamp(t) * 60) / 60; alpha = Math.round(clamp(alpha) * 100) / 100
  const key = a + b + t + '/' + alpha
  let v = cache.get(key)
  if (!v) { const x = rgb(a), y = rgb(b); v = `rgba(${x.map((n, i) => Math.round(n + (y[i] - n) * t)).join(',')},${alpha})`; cache.set(key, v) }
  return v
}
export const fade = (a, alpha) => mix(a, a, 0, alpha)
const hex = (a, b, t) => '#' + rgb(a).map((n, i) => Math.round(n + (rgb(b)[i] - n) * t).toString(16).padStart(2, '0')).join('')

const { accent, hot, ground } = CONFIG.colors
export const T = {
  accent, hot, ground, white: '#ffffff', black: '#000000',
  a1: hex(accent, '#ffffff', .24),   // lifted
  a2: hex(accent, '#ffffff', .42),
  a3: hex(accent, '#ffffff', .64),
  a4: hex(accent, '#ffffff', .78),
  d1: hex(accent, '#000014', .16),   // shaded
  d2: hex(accent, '#000014', .34),
  d3: hex(accent, '#000014', .52),
}
// a solid, from steel (0) to lit (1)
const mats = new Map()
export function solidMat(t = 0) {
  t = Math.round(clamp(t) * 20) / 20
  if (!mats.has(t)) mats.set(t, {
    side: [[0, mix('#19191d', T.d1, t)], [.6, mix('#101013', T.d2, t)], [1, mix('#0b0b0d', T.d3, t)]],
    face: [[0, mix('#1c1c21', T.a1, t)], [1, mix('#0f0f12', T.accent, t)]],
    edge: mix('#3b3c43', T.a1, t), rim: mix('#6c6e79', T.a3, t),
  })
  return mats.get(t)
}
// a small record, from loose grey (0) to clean (1)
const recs = new Map()
export function recordMat(t = 1) {
  t = Math.round(clamp(t) * 12) / 12
  if (!recs.has(t)) recs.set(t, {
    top: mix('#34353c', T.a2, t), left: mix('#1b1b20', T.accent, t), right: mix('#141417', T.d1, t), edge: mix('#7c7f8a', T.a4, t),
  })
  return recs.get(t)
}
