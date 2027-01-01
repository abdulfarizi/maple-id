// M-ID · the Heddle-style section on the homepage (copied from the Heddle template, see THIRD-PARTY.md).
// It is mounted in a shadow root, so its CSS and the M-ID site cannot change each other.
// It loads only on the homepage: when the home is drawn, the section is added after it.
const BASE = '/assets/heddle/'
const MARKUP = `
  <section class="hero" id="top" data-hero>
    <canvas class="art" data-silk aria-hidden="true"></canvas>
    <div class="riders" data-riders aria-hidden="true"></div>
    <div class="wrap" data-hero-copy>
      <h1><span data-text="hero.title">Your data, straightened out.</span> <span class="soft" data-text="hero.lead">Heddle cleans it, joins it and feeds it to your AI models.</span></h1>
      <div class="btns"><a class="btn btn-light" data-link="start">Start free</a><a class="btn btn-quiet" data-link="demo">Book a demo</a></div>
    </div>
  </section>

  <section class="how" id="how" data-how>
    <div class="how-screen">
      <div class="wrap">
        <div class="how-copy">
          <h2 data-reveal><span data-text="how.title">Nothing messy gets through.</span> <span class="soft" data-text="how.more">Four steps from raw to ready.</span></h2>
          <ol class="steps" data-step-list></ol>
        </div>
        <div class="stage lit" data-stage><canvas class="art" data-tower aria-hidden="true"></canvas><div class="tags" data-tags aria-hidden="true"></div><div class="record" data-record aria-hidden="true"></div></div>
      </div>
    </div>
  </section>

  <section class="features wrap" id="features">
    <h2 data-reveal><span data-text="features.title">Data your models can lean on.</span> <span class="soft" data-text="features.more">Clean, current and locked down.</span></h2>
    <div class="grid">
      <article class="card lit" data-card="versions"><canvas aria-hidden="true"></canvas><p class="note" data-note aria-hidden="true"></p><h3 data-text="features.versions.title">Go back to any version</h3><p data-text="features.versions.line">Every change is kept for a year.</p></article>
      <article class="card lit" data-card="access"><canvas aria-hidden="true"></canvas><p class="note" data-note aria-hidden="true"></p><h3 data-text="features.access.title">Private stays private</h3><p data-text="features.access.line">Set access down to a single field.</p></article>
      <article class="card lit" data-card="live"><canvas aria-hidden="true"></canvas><p class="note" data-note aria-hidden="true"></p><h3 data-text="features.live.title">Fresh to the second</h3><p data-text="features.live.line">New rows land while you watch.</p></article>
      <article class="card half lit" data-card="merge"><canvas aria-hidden="true"></canvas><p class="note" data-note aria-hidden="true"></p><div class="names" data-names aria-hidden="true"></div><h3 data-text="features.merge.title">One record per customer</h3><p data-text="features.merge.line">Four spellings of the same person become one.</p></article>
      <article class="card half lit" data-card="sources"><canvas aria-hidden="true"></canvas><p class="note" data-note aria-hidden="true"></p><h3 data-text="features.sources.title">Plug in what you have</h3><p data-text="features.sources.line">Tables, files, events and apps.</p></article>
    </div>
  </section>

  <section class="scale wrap" id="scale"><div class="panel lit" data-scale><canvas class="art" data-cloth aria-hidden="true"></canvas><h2 data-scale-title>4.2 billion rows a day, <span class="soft">all in line.</span></h2><p class="count" data-count aria-hidden="true"></p></div></section>

  <section class="close wrap" id="start">
    <div class="close-top"><h2 data-reveal><span data-text="close.title">Bring your messiest table.</span> <span class="soft" data-text="close.more">See it clean in minutes.</span></h2><div class="btns" data-reveal-block><a class="btn btn-light" data-link="finalStart">Start free</a><a class="btn btn-quiet" data-link="finalDemo">Book a demo</a></div></div>
    <div class="word"><canvas class="art" data-word aria-hidden="true"></canvas></div>
    <footer><span data-text="footer.note">© 2026 Heddle</span><nav aria-label="Footer" data-foot-links></nav></footer>
  </section>
`

function loadScript(src, test) {
  return new Promise((resolve, reject) => {
    if (test && test()) return resolve()
    const s = document.createElement('script')
    s.src = src; s.onload = resolve; s.onerror = reject
    document.head.appendChild(s)
  })
}

let loading = null
function loadEngine() {
  loading ??= loadScript(BASE + 'vendor/gsap.min.js', () => window.gsap)
    .then(() => loadScript(BASE + 'vendor/ScrollTrigger.min.js', () => window.ScrollTrigger))
    .then(() => import(BASE + 'js/main.js'))
  return loading
}

// the element that scrolls the page around the section (M-ID's pager scrolls inside a section, not the window)
function scrollerOf(el) {
  for (let p = el.parentElement; p && p !== document.documentElement; p = p.parentElement) {
    const o = getComputedStyle(p).overflowY
    if ((o === 'auto' || o === 'scroll') && p.scrollHeight > p.clientHeight) return p
  }
  return window
}

function mount(home) {
  const parent = home.parentElement
  if (!parent || parent.querySelector(':scope > .hd-host')) return
  // drop animations left behind by an earlier copy of the section
  if (window.ScrollTrigger) for (const st of ScrollTrigger.getAll()) if (!st.trigger || !document.contains(st.trigger)) st.kill()

  const host = document.createElement('div')
  host.className = 'hd-host js'
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) host.classList.add('calm')
  const shadow = host.attachShadow({ mode: 'open' })
  shadow.innerHTML = `<link rel="stylesheet" href="${BASE}heddle.css">` + MARKUP
  parent.append(host)

  loadEngine().then(mod => mod.start(host, scrollerOf(host))).catch(err => {
    console.warn('M-ID: the design section could not start', err)
    host.remove()
  })
}

const checked = new WeakSet()
function check() {
  const home = document.getElementById('maple-home')
  if (home && !checked.has(home)) { checked.add(home); mount(home) }
}
new MutationObserver(check).observe(document.body, { childList: true, subtree: true })
check()
