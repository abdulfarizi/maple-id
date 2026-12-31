// Puts the words in place, then plays the page. Everything here moves slowly on purpose.
import { CONFIG } from '../config.js'
import { Stage, clamp, lerp } from './iso.js'
import { createSilk } from './silk.js'
import { createTower } from './tower.js'
import { createMerge, createVersions, createSources, createVault, createLive } from './cards.js'
import { createCloth, createWordmark } from './cloth.js'
import { createRiders, morph } from './riders.js'

// The page's words, drawings and motion, mounted into one host element (see mount.js).
// Everything is looked up inside host.shadowRoot, so the template's CSS and the M-ID site cannot touch each other.
export function start(host, scroller = window) {
const { gsap, ScrollTrigger } = window
const ROOT = host.shadowRoot
const $ = (q, el = ROOT) => el.querySelector(q), $$ = (q, el = ROOT) => [...el.querySelectorAll(q)]
gsap.registerPlugin(ScrollTrigger)
ScrollTrigger.config({ ignoreMobileResize: true })
if (scroller !== window) ScrollTrigger.defaults({ scroller })
// the page's own scroll position, whichever element scrolls it
const scrolled = () => scroller === window ? scrollY : scroller.scrollTop
const pageTop = el => el.getBoundingClientRect().top - (scroller === window ? 0 : scroller.getBoundingClientRect().top) + scrolled()
Stage.still = host.classList.contains('calm')
const root = host, calm = host.classList.contains('calm')
const fine = matchMedia('(hover: hover) and (pointer: fine)').matches

// ---- words, links and colours, from config.js ------------------------------------------------------
for (const [k, v] of Object.entries(CONFIG.colors)) root.style.setProperty('--' + k, v)
const setLines = (el, text) => { el.textContent = ''; text.split('\n').forEach((l, i) => { if (i) el.append(document.createElement('br')); el.append(i ? ' ' + l : l) }) }
for (const el of $$('[data-text]')) setLines(el, el.dataset.text.split('.').reduce((o, k) => o[k], CONFIG))
for (const el of $$('[data-link]')) { const l = CONFIG.links[el.dataset.link]; if (l) { el.textContent = l.label; el.href = l.href } else el.remove() }
for (const box of $$('[data-links],[data-menu-links],[data-foot-links]')) for (const l of CONFIG.nav) { const a = document.createElement('a'); a.href = l.href; a.textContent = l.label; box.append(a) }

const steps = CONFIG.how.steps
$('[data-step-list]').innerHTML = steps.map((s, i) => `<li><button class="step" type="button" aria-pressed="${!i}"><span><strong></strong><em></em></span></button></li>`).join('')
const stepEls = $$('.step')
stepEls.forEach((el, i) => { $('strong', el).textContent = steps[i].name; $('em', el).textContent = '. ' + steps[i].line })
// only the current step shows its sentence; the others close to one line
const fitSteps = () => stepEls.forEach((el, n) => { const t = el.firstChild, line = parseFloat(getComputedStyle(t).lineHeight); t.style.height = (el.getAttribute('aria-pressed') === 'true' ? t.scrollHeight : line) + 'px' })
for (const el of $$('.btns .btn-quiet')) el.insertAdjacentHTML('beforeend', '<svg class="go" width="14" height="10" viewBox="0 0 14 10" aria-hidden="true"><path d="M2 5h7"/><path d="M5.5 1.5 9 5 5.5 8.5"/></svg>')
const tagEls = steps.map(s => (s.tags || []).map(([name, count]) => {
  const el = document.createElement('div'); el.className = 'tag'; el.append(name)
  const b = document.createElement('b'); b.textContent = count.toLocaleString('en'); el.append(b); $('[data-tags]').append(el)
  return { el, b, count, o: { v: 0, n: count }, w: 0 }
}))

// ---- text that blurs in, a word at a time ----------------------------------------------------------
function split(el) {
  for (const node of [...el.childNodes]) {
    if (node.nodeType !== 3) continue
    const out = document.createDocumentFragment()
    for (const p of node.textContent.split(/(\s+)/).filter(Boolean)) { if (/^\s+$/.test(p)) out.append(' '); else { const s = document.createElement('span'); s.className = 'w'; s.textContent = p; out.append(s) } }
    node.replaceWith(out)
  }
  return $$('.w', el)
}
const blurIn = (els, o = {}) => gsap.fromTo(els, { opacity: 0, y: 8, filter: 'blur(8px)' }, { opacity: 1, y: 0, filter: 'blur(0px)', duration: 1.3, ease: 'power2.out', stagger: .045, clearProps: 'filter,transform', ...o })

// ---- the drawings ----------------------------------------------------------------------------------
const silk = createSilk(), silkStage = new Stage($('[data-silk]'), silk, true), S = silk.state
const tower = createTower(), towerStage = new Stage($('[data-tower]'), tower, true), M = tower.state
const kinds = { merge: createMerge, versions: createVersions, sources: createSources, access: createVault, live: createLive }
const cards = $$('[data-card]').map(el => { const scene = kinds[el.dataset.card](); return { el, scene, s: scene.state, kind: el.dataset.card, stage: new Stage($('canvas', el), scene) } })
const cloth = createCloth(), clothStage = new Stage($('[data-cloth]'), cloth, true)
const word = createWordmark(CONFIG.brand.name, 'Allo, system-ui, sans-serif'), wordStage = new Stage($('[data-word]'), word, true)
document.fonts.load('400 100px Allo', CONFIG.brand.name).then(() => { word.read(); wordStage.dirty = true; if (calm) wordStage.draw(0, 0) })

const riders = createRiders($('[data-riders]'), silk, silkStage, CONFIG.hero.records)
// one record in the corner of the machine, put right step by step
const R = CONFIG.how.record, recordEl = $('[data-record]'), fields = [...R.raw, R.joined].map(t => { const el = document.createElement('span'); el.textContent = t; recordEl.append(el); return el })
function record(i) {
  recordEl.classList.toggle('clean', i > 0); recordEl.classList.toggle('joined', i > 1)
  R.raw.forEach((raw, k) => { const to = i ? R.clean[k] : raw; calm ? (fields[k].textContent = to) : morph(fields[k], to, 1100) })
}

// the small readout in the corner of each card
const F = CONFIG.features
const note = Object.fromEntries(cards.map(({ el, kind }) => { const p = $('[data-note]', el), v = document.createElement('b'); p.append(F[kind].note, v); return [kind, v] }))
const say = (kind, text) => { const el = note[kind]; if (el.said === text) return; el.said = text; calm ? (el.textContent = text) : morph(el, text, 420) }
const hidden = '\u2022'.repeat(6)
note.versions.textContent = note.versions.said = F.versions.dates[4]; note.access.textContent = note.access.said = hidden; note.merge.textContent = '1'; note.sources.textContent = '4'
const count = $('[data-count]'), countNum = document.createElement('b'); count.append(CONFIG.scale.counter, countNum)
let lastRate = -9
const put = (el, text) => { if (el.shown !== text) el.textContent = el.shown = text }
function readouts(t) {
  const m = merge.s.copies, live = cards.find(c => c.kind === 'live').s, src = cards.find(c => c.kind === 'sources').s
  put(note.merge, tag.v > .5 ? '1' : String(Math.max(1, m.filter(c => c.x < .8).length))); put(note.sources, String(src.plug.filter(p => p.v > .9).length))
  if (t - lastRate > .28) { lastRate = t; note.live.textContent = Math.round(F.live.rate * live.grow * (1 + .06 * Math.sin(t * .9) + .03 * Math.sin(t * 2.7))).toLocaleString('en') }
  if (!clothStage.seen && !calm) return
  const d = new Date(); countNum.textContent =Math.floor(CONFIG.scale.perDay * (d - new Date(d.getFullYear(), d.getMonth(), d.getDate())) / 864e5).toLocaleString('en')
}

// the names on the merge card follow its drawing
const merge = cards.find(c => c.kind === 'merge'), f = CONFIG.features.merge
const names = [...f.from, f.to].map((n, i) => { const el = document.createElement('div'); el.className = i === 4 ? 'name done' : 'name'; el.textContent = n; $('[data-names]').append(el); return el })
const tag = { v: 1 }
function placeNames() {
  const st = merge.stage; if (!st.w) return
  const v = merge.scene.view(st.w, st.h), room = st.w > 460
  const wide = names.map(n => n.offsetWidth), gap = 14, all = wide.slice(0, 4).reduce((a, b) => a + b + gap, -gap)
  let run = Math.max(16, -232 * v.k + v.x - all / 2)
  names.forEach((el, i) => {
    const last = i === 4, o = last ? { x: 0, a: tag.v } : merge.s.copies[i], x = last ? 196 * v.k + v.x - wide[4] / 2 : run, a = o.a * (1 - clamp(o.x * 1.6))
    run += wide[i] + gap
    el.style.opacity = a; el.style.visibility = a > .01 && (room || last) ? '' : 'hidden'; el.style.transform = `translate(${x}px,${(last ? 168 : 112) * v.k + v.y}px)`
  })
}
function placeTags() {
  const a = tower.anchors, w = towerStage.w
  tagEls.forEach((set, i) => set.forEach((t, n) => {
    if (t.o.v < .01 || !a[i]) { t.el.style.visibility = 'hidden'; return }
    t.w ||= t.el.offsetWidth
    const p = a[i][n] || a[i][0]; let x = p[0] + 12, y = p[1] - 9
    if (!i && !n) { x = p[0] - t.w - 12; if (w < 560) y = p[1] - 62 }
    else if (!i && n === 1) y = Math.min(y, a[0][2][1] - 32)
    x = clamp(x, 12, w - t.w - 12)
    t.el.style.visibility = 'visible'; t.el.style.opacity = clamp(t.o.v); t.el.style.filter = t.o.v < .98 ? `blur(${(1 - clamp(t.o.v)) * 6}px)` : ''
    t.el.style.transform = `translate(${x}px,${y}px)`; const total = Math.round(t.o.n); if (t.shown !== total) { t.shown = total; t.b.textContent = total.toLocaleString('en') }
  }))
}

// ---- the four steps --------------------------------------------------------------------------------
const POSE = [ // what stands over the tray at each step
  { src: 1, scr: 0, lit: 0, order: 0, flow: 1, sift: 0, cap: 0, core: 0, rise: 0 },
  { src: 0, scr: 1, lit: 1, order: 1, flow: 0, sift: 1, cap: 0, core: 0, rise: 0 },
  { src: 0, scr: 0, lit: 1, order: 1, flow: 0, sift: 0, cap: 1, core: 0, rise: 0 },
  { src: 0, scr: 0, lit: 1, order: 1, flow: 0, sift: 0, cap: 0, core: 1, rise: 1 },
]
let step = -1, joinLoop
function setStep(i, now = calm) {
  if (i === step) return
  const from = step; step = i
  stepEls.forEach((el, n) => { el.setAttribute('aria-pressed', n === i) }); fitSteps()
  const p = POSE[i], D = now ? 0 : 1, wait = from < 0 ? 0 : .3
  const go = (o, v, d, delay = 0, ease = 'power3.out') => gsap.to(o, { ...v, duration: d * D, delay: delay * D, ease, overwrite: 'auto' })
  joinLoop?.kill(); gsap.killTweensOf([M, ...M.src, ...M.scr]); record(i)
  M.src.forEach((o, n) => (p.src ? go(o, { v: 1 }, 1.4, wait + n * .12) : go(o, { v: 0 }, .7, n * .04, 'power2.inOut')))
  M.scr.forEach((o, n) => (p.scr ? go(o, { v: 1 }, 1.4, wait + (2 - n) * .14) : go(o, { v: 0 }, .7, n * .05, 'power2.inOut')))
  go(M, { flow: p.flow }, .8, p.flow ? 1 : 0, 'none'); go(M, { sift: p.sift }, .8, p.sift ? 1.1 : 0, 'none')
  go(M, { order: p.order }, 1.6, i === 1 ? .7 : 0, 'power2.inOut'); go(M, { lit: p.lit }, 1.6, i === 1 ? .9 : 0, 'power2.inOut')
  go(M, { core: p.core }, p.core ? 1.6 : .7, p.core ? wait : 0, p.core ? 'power3.out' : 'power2.inOut'); go(M, { rise: p.rise }, .9, p.rise ? 1.2 : 0, 'none')
  go(M, { cap: p.cap }, .6, p.cap ? wait : 0, 'power1.inOut'); M.bump = 0; M.wave = 2
  if (p.cap) {
    M.land = now ? 1 : 0
    if (!now) joinLoop = gsap.timeline({ delay: 1, repeat: -1, repeatDelay: 1 }).to(M, { land: 1, duration: 1.9, ease: 'sine.inOut' }).to(M, { cap: 0, duration: .9, ease: 'power1.inOut' }, 4.4).set(M, { land: 0 }).to(M, { cap: 1, duration: .9, ease: 'power1.inOut' })
  }
  tagEls.forEach((set, n) => set.forEach((t, k) => {
    gsap.killTweensOf(t.o)
    if (n !== i) gsap.to(t.o, { v: 0, duration: .4 * D })
    else { const late = .8 + k * .14; if (D) t.o.n = 0; gsap.to(t.o, { v: 1, duration: 1 * D, delay: late * D, ease: 'power2.out' }); gsap.to(t.o, { n: t.count, duration: 1.8 * D, delay: late * D, ease: 'power2.out' }) }
  }))
  if (calm) { towerStage.draw(2.2, 0); placeTags() }
}
const howEl = $('[data-how]')
const stepTop = i => pageTop(howEl) + (howEl.offsetHeight - innerHeight) * (i + .5) / steps.length
function goTo(target) {
  const y = typeof target === 'number' ? target : pageTop(target)
  if (scroller === window) window.scrollTo({ top: y, behavior: 'smooth' }); else scroller.scrollTo({ top: y, behavior: 'smooth' })
}

// ---- what each card does when it comes into view, and again under the pointer -----------------------
let leafed = -1
function leaf(s, k) {   // draw one version out of the stack; the ones beside it lean along
  if (k === leafed) return
  leafed = k; say('versions', F.versions.dates[k])
  s.discs.forEach((d, i) => gsap.to(d, { out: i === k ? 1 : Math.abs(i - k) === 1 ? .1 : 0, duration: i === k ? 1.1 : .9, ease: 'power3.out', overwrite: true }))
}
const play = {
  merge({ s }) {
    const tl = gsap.timeline(), ease = 'power2.inOut'
    tl.to(s, { fill: 0, duration: .01 }).set(tag, { v: 0 }, 0)
    s.copies.forEach((c, i) => tl.set(c, { x: 0, a: 0 }, 0).to(c, { a: 1, duration: 1, ease: 'power1.out' }, .1 + (3 - i) * .1))
    ;[3, 2, 1, 0].forEach((i, n) => { const c = s.copies[i], t = 1.1 + n * .34; tl.to(c, { x: 1, duration: 1.1, ease }, t).to(c, { a: 0, duration: .3 }, t + .85).to(s, { fill: .25 + n * .25, duration: .8, ease: 'power2.out' }, t + .75) })
    tl.to(tag, { v: 1, duration: 1 }, 3.1)
    s.copies.forEach((c, i) => tl.set(c, { x: 0 }, 3.7).to(c, { a: 1, duration: 1.2 }, 3.75 + (3 - i) * .1))
    return tl
  },
  versions({ s }) { const tl = gsap.timeline(); s.discs.forEach(d => { d.out = 0 }); return tl.add(() => leaf(s, 4), .3) },
  sources({ s }) {
    const tl = gsap.timeline(); tl.set(s, { hub: 0 }).set(s.plug, { v: 0 })
    ;[0, 1, 3, 2].forEach((i, n) => tl.to(s.plug[i], { v: 1, duration: 1.3, ease: 'power3.out' }, .1 + n * .18))
    return tl.to(s, { hub: 1, duration: 1.4, ease: 'power1.inOut' }, .8)
  },
  access({ s }, again) {
    const tl = gsap.timeline()
    if (again) tl.to(s, { lock: 0, duration: .6, ease: 'power2.inOut' }).add(() => say('access', F.access.secret), .3).to(s, { lift: .4, duration: 1, ease: 'power2.inOut' }, .3); else tl.set(s, { lock: 0, lift: 1 }).add(() => say('access', F.access.secret), .1)
    return tl.to(s, { lift: 0, duration: 1.4, ease: 'power2.inOut' }, again ? 1.9 : .5).to(s, { lock: 1, duration: .8, ease: 'power2.inOut' }, '>-.1').add(() => say('access', hidden), '<.2')
  },
  live({ s }) { return gsap.timeline().set(s, { grow: 0 }).to(s, { grow: 1, duration: 2.2, ease: 'power2.out' }) },
}

// ---- go --------------------------------------------------------------------------------------------
const scaleTitle = $('[data-scale-title]'), [before, after] = CONFIG.scale.title.split('{n}'), decimals = (String(CONFIG.scale.number).split('.')[1] || '').length
const titleIs = n => { scaleTitle.textContent = before + n + after + ' '; const more = document.createElement('span'); more.className = 'soft'; more.textContent = CONFIG.scale.more; scaleTitle.append(more) }
titleIs(CONFIG.scale.number)
const EDGE = 40

function still() {
  S.edge = EDGE; setStep(1, true); root.classList.add('settled')
  const all = () => { Stage.all.forEach(s => { s.size() }); placeTags(); placeNames(); riders(0, 1); readouts(0) }
  addEventListener('resize', all); all(); document.fonts.ready.then(all)
  stepEls.forEach((el, i) => el.addEventListener('click', () => setStep(i, true)))
}

function moving() {
  gsap.ticker.lagSmoothing(500, 33)

  // the opening: thread is drawn across the page, then its folds settle
  const copy = $('[data-hero-copy]'), words = $$('h1 > span', copy).flatMap(split), fold = { edge: 1500, scroll: 0 }
  copy.style.visibility = 'visible'; gsap.set([...words, $('.btns', copy)], { opacity: 0 })
  S.show = 0; S.light = 0; S.edge = fold.edge
  const intro = gsap.timeline({ delay: .1, onComplete: () => root.classList.add('settled') })
    .to(S, { show: 1, duration: 2.4, ease: 'power2.inOut' }, 0)
    .to(fold, { edge: EDGE, duration: 3.6, ease: 'power2.inOut' }, .5)
    .to(S, { light: 1, duration: 2.4, ease: 'power1.inOut' }, 1.6)
    .add(blurIn(words), .9).add(blurIn($('.btns', copy)), 1.6)
  if (scrolled() > innerHeight * .3) intro.progress(1)
  // scrolling straightens the rest
  gsap.to(fold, { scroll: 1, ease: 'none', scrollTrigger: { trigger: $('[data-hero]'), start: 'top top', end: 'bottom top', scrub: 1.2 } })
  gsap.to(copy, { y: -40, opacity: 0, ease: 'none', scrollTrigger: { trigger: $('[data-hero]'), start: '12% top', end: '62% top', scrub: .6 } })

  gsap.ticker.add((t, ms) => {
    S.edge = fold.edge - fold.scroll * 760
    Stage.tick(t, ms)
    if (towerStage.seen) placeTags()
    if (merge.stage.seen) placeNames()
    if (silkStage.seen) riders(Math.min(ms / 1000, .05), S.light)
    if (merge.stage.seen || clothStage.seen || cards[2].stage.seen) readouts(t)
  })

  // the four steps
  gsap.fromTo($('[data-stage]'), { opacity: 0, y: 40 }, { opacity: 1, y: 0, duration: 1.6, ease: 'power3.out', clearProps: 'transform', scrollTrigger: { trigger: howEl, start: 'top 60%', once: true } })
  gsap.fromTo(stepEls, { opacity: 0, y: 10, filter: 'blur(6px)' }, { opacity: 1, y: 0, filter: 'blur(0px)', duration: 1.2, stagger: .08, ease: 'power2.out', clearProps: 'filter,transform', scrollTrigger: { trigger: howEl, start: 'top 45%', once: true } })
  Object.assign(M, { lit: 0, order: 0, flow: 0, sift: 0, cap: 0, core: 0, rise: 0, wave: 2 })
  const onHow = self => { if (self.isActive || self.progress > 0) setStep(clamp(Math.floor(self.progress * steps.length), 0, steps.length - 1)) }
  ScrollTrigger.create({ trigger: howEl, start: 'top 45%', once: true, onEnter: () => step < 0 && setStep(0) })
  ScrollTrigger.create({ trigger: howEl, start: 'top top', end: 'bottom bottom', onUpdate: onHow, onRefresh: onHow })
  stepEls.forEach((el, i) => el.addEventListener('click', () => goTo(stepTop(i))))
  addEventListener('resize', () => tagEls.flat().forEach(t => { t.w = 0 }))

  // headings
  for (const el of $$('[data-reveal]')) { const w = $$(':scope > span', el).flatMap(split); el.style.visibility = 'visible'; gsap.set(w, { opacity: 0 }); ScrollTrigger.create({ trigger: el, start: 'top 84%', once: true, onEnter: () => blurIn(w) }) }
  for (const el of $$('[data-reveal-block]')) { gsap.set(el, { opacity: 0, visibility: 'visible' }); ScrollTrigger.create({ trigger: el, start: 'top 90%', once: true, onEnter: () => blurIn(el, { delay: .2 }) }) }

  // cards
  for (const card of cards) {
    const { el, s, kind, stage, scene } = card
    if (kind === 'merge') { s.fill = 0; tag.v = 0; s.copies.forEach(c => { c.a = 0 }) }
    if (kind === 'versions') s.discs.forEach(d => { d.out = 0 }); if (kind === 'sources') { s.hub = 0; s.plug.forEach(p => { p.v = 0 }) }
    if (kind === 'access') { s.lift = 1; s.lock = 0 } if (kind === 'live') s.grow = 0
    let tl
    gsap.fromTo(el, { opacity: 0, y: 28 }, { opacity: 1, y: 0, duration: 1.4, ease: 'power3.out', clearProps: 'transform', scrollTrigger: { trigger: el, start: 'top 88%', once: true } })
    ScrollTrigger.create({ trigger: el, start: 'top 72%', once: true, onEnter: () => { tl = play[kind](card, false) } })
    if (fine) {
      if (kind !== 'versions' && kind !== 'live') el.addEventListener('pointerenter', () => { if (tl && !tl.isActive()) tl = play[kind](card, true) })
      if (kind === 'live') el.addEventListener('pointermove', e => scene.hover(stage.local(e)))
      if (kind === 'versions') { el.addEventListener('pointermove', e => { const r = stage.el.getBoundingClientRect(), f = (e.clientY - r.top) / r.height; if (tl && !tl.isActive()) leaf(s, 7 - clamp(Math.floor((f - .24) / .5 * 8), 0, 7)) }); el.addEventListener('pointerleave', () => { if (tl) leaf(s, 4) }) }
    } else el.addEventListener('click', () => { if (tl && !tl.isActive()) kind === 'versions' ? leaf(s, (leafed + 3) % 8) : (tl = play[kind](card, true)) })
  }

  // the band weaves itself as it passes, and the number climbs with it
  const cs = cloth.state; cs.weave = 0
  titleIs((0).toFixed(decimals))
  const scaleWords = [...split(scaleTitle), ...split($('.soft', scaleTitle))], num = scaleWords.find(w => /\d/.test(w.textContent)), numFrame = num?.textContent || ''
  scaleTitle.style.visibility = 'visible'; gsap.set(scaleWords, { opacity: 0 })
  ScrollTrigger.create({ trigger: $('[data-scale]'), start: 'top 60%', once: true, onEnter: () => blurIn(scaleWords) })
  gsap.to(cs, { weave: 1, ease: 'none', onUpdate: () => { if (num) num.textContent = numFrame.replace(/[\d.]+/, (CONFIG.scale.number * clamp((cs.weave - .1) / .85)).toFixed(decimals)) }, scrollTrigger: { trigger: $('[data-scale]'), start: 'top 85%', end: 'center 48%', scrub: 1.2 } })

  word.state.rise = 0
  gsap.to(word.state, { rise: 1, duration: 3, ease: 'power1.inOut', scrollTrigger: { trigger: $('[data-word]'), start: 'top 80%', once: true } })

  // the edge of a panel catches the light nearest the pointer
  if (fine) host.addEventListener('pointermove', e => { for (const el of $$('.lit')) {
    const r = el.getBoundingClientRect(), x = e.clientX - r.left, y = e.clientY - r.top, near = x > -260 && y > -260 && x < r.width + 260 && y < r.height + 260
    if (near !== el.near) el.classList.toggle('near', el.near = near)
    if (near) { el.style.setProperty('--mx', x + 'px'); el.style.setProperty('--my', y + 'px') }
  } }, { passive: true })
  $('[data-hero]').addEventListener('pointermove', e => silk.hover(silkStage.local(e)))
  $('[data-scale]').addEventListener('pointermove', e => cloth.hover(clothStage.local(e)))
  $('[data-word]').addEventListener('pointermove', e => word.hover(wordStage.local(e)))
}
calm ? still() : moving()
fitSteps(); addEventListener('resize', fitSteps); document.fonts.ready.then(fitSteps)

document.fonts.ready.then(() => ScrollTrigger.refresh())

}
