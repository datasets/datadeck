/* DataDeck "Hybrid" page. Vanilla JS, no dependencies.
   - draws the small charts
   - split-flap cells
   - three looping demos (hero deck, Collect, See what moved): transform/opacity only,
     run only while on screen and the tab is visible, with a pause control,
     and composed stills under prefers-reduced-motion
   - the timeline: current year, plates reveal, sticky columns
   - the Fast filter, the draft post, platform name */
(function () {
  'use strict';
  var $ = function (s, r) { return (r || document).querySelector(s); };
  var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };
  var reduced = window.matchMedia('(prefers-reduced-motion: reduce)');
  var root = document.documentElement;

  /* ---------------- charts ---------------- */
  function rng(seed) { return function () { seed = (seed * 16807) % 2147483647; return seed / 2147483647; }; }
  function scale(vals, w, h, p) {
    var min = Math.min.apply(null, vals), max = Math.max.apply(null, vals);
    return vals.map(function (v, i) {
      return [p[3] + i / (vals.length - 1) * (w - p[1] - p[3]), h - p[2] - (v - min) / (max - min || 1) * (h - p[0] - p[2])];
    });
  }
  function d(pts) { return pts.map(function (p, i) { return (i ? 'L' : 'M') + p[0].toFixed(1) + ' ' + p[1].toFixed(1); }).join(''); }
  function mark(p) { return '<rect class="mk" x="' + (p[0] - 3.5).toFixed(1) + '" y="' + (p[1] - 3.5).toFixed(1) + '" width="7" height="7"/>'; }
  var W = 260, H = 120, PAD = [14, 14, 14, 10];

  var GDP = [2.7, 2.8, 3.1, 3.1, 2.8, 3.4, 3.3, 2.6, -2.9, 6.3, 3.1, 2.8, 2.8, 2.6, 2.1];
  function bars(w, h, pad, labels) {
    var max = 6.6, min = -3.4, n = GDP.length;
    var iw = (w - pad[1] - pad[3]) / n, bw = iw * 0.68;
    var y = function (v) { return pad[0] + (max - v) / (max - min) * (h - pad[0] - pad[2]); };
    var out = '<line class="ax" x1="' + pad[3] + '" x2="' + (w - pad[1]) + '" y1="' + y(0) + '" y2="' + y(0) + '"/>';
    GDP.forEach(function (v, i) {
      var x = pad[3] + i * iw + (iw - bw) / 2, top = Math.min(y(v), y(0)), hh = Math.abs(y(v) - y(0));
      var last = i === n - 1;
      out += '<rect class="' + (last ? 'mk' : 'br') + '" x="' + x.toFixed(1) + '" y="' + top.toFixed(1) + '" width="' + bw.toFixed(1) + '" height="' + hh.toFixed(1) + '"/>';
      if (labels && (i % 2 === 0 || last)) out += '<text x="' + (x + bw / 2).toFixed(1) + '" y="' + (h - 4) + '" text-anchor="middle">' + (2012 + i) + '</text>';
      if (labels && (last || v < 0 || v > 6)) out += '<text x="' + (x + bw / 2).toFixed(1) + '" y="' + (v < 0 ? y(v) + 11 : y(v) - 4).toFixed(1) + '" text-anchor="middle" style="fill:#111;font-weight:500">' + (v > 0 ? '+' : '−') + Math.abs(v).toFixed(1) + '</text>';
    });
    return out;
  }

  var CHARTS = {
    co2: function () {              // monthly, 2017 to early 2027: a rising trend with a gentle yearly wave
      var v = [], t;
      for (var m = 0; m <= 120; m++) { t = m / 12; v.push(402 + 2.3 * t + 0.02 * t * t + 2.1 * Math.sin(2 * Math.PI * (t - 0.12)) + 0.45 * Math.sin(4 * Math.PI * (t - 0.02))); }
      var p = scale(v, W, H, [20, 14, 20, 10]);
      return '<path class="ln" d="' + d(p) + '"/>' + mark(p[p.length - 1]);
    },
    temp: function () {
      var r = rng(7), v = [];
      for (var i = 0; i < 147; i++) v.push(-0.22 + 0.000068 * i * i + (r() - 0.5) * 0.3);
      var p = scale(v, W, H, PAD), zero = p[40][1] + 6;
      return '<line class="ax" x1="10" x2="246" y1="' + zero + '" y2="' + zero + '"/><path class="ln" d="' + d(p) + '"/>' + mark(p[p.length - 1]);
    },
    gdp: function () { return bars(W, H, [12, 12, 10, 12], false); },
    gdpbig: function (svg) { svg.setAttribute('viewBox', '0 0 560 190'); return bars(560, 190, [18, 6, 20, 6], true); },
    pop: function () {
      var v = [];
      for (var y = 1950; y <= 2100; y += 2) v.push(2.2 + 8.3 / (1 + Math.exp(-(y - 2003) / 27)));
      var p = scale(v, W, H, PAD), cut = 39;
      return '<path class="ln" d="' + d(p.slice(0, cut)) + '"/><path class="dash" d="' + d(p.slice(cut - 1)) + '"/>' + mark(p[cut - 1]);
    },
    ice: function () {
      var r = rng(31), v = [];
      for (var i = 0; i < 48; i++) v.push(7.4 - 0.075 * i + (r() - 0.5) * 1.3);
      var p = scale(v, W, H, PAD);
      return '<path class="ln" d="' + d(p) + '"/>' + mark(p[p.length - 1]);
    },
    steps: function () {
      var r = rng(5), v = [], cur = 2;
      for (var i = 0; i < 40; i++) { if (r() > 0.78) cur += 1 + Math.floor(r() * 2); v.push(cur); }
      var p = scale(v, W, H, PAD), s = '';
      p.forEach(function (q, i) { s += i ? 'H' + q[0].toFixed(1) + 'V' + q[1].toFixed(1) : 'M' + q[0].toFixed(1) + ' ' + q[1].toFixed(1); });
      return '<path class="ln" d="' + s + '"/>' + mark(p[p.length - 1]);
    }
  };
  $$('svg[data-chart]').forEach(function (svg) {
    svg.setAttribute('viewBox', '0 0 ' + W + ' ' + H);
    var f = CHARTS[svg.getAttribute('data-chart')];
    if (f) svg.innerHTML = f(svg);
  });

  /* ---------------- split-flap ---------------- */
  function buildFlap(el, text, hot) {
    el.textContent = '';
    var sr = document.createElement('span'); sr.className = 'vh'; sr.textContent = text; el.appendChild(sr);
    text.split('').forEach(function (c, i) {
      var cell = document.createElement('span'); cell.className = 'cell' + (hot && hot[i] ? ' hot' : '') + (c === ' ' ? ' sp' : ''); cell.setAttribute('aria-hidden', 'true');
      var ch = document.createElement('span'); ch.className = 'ch'; ch.textContent = c; cell.appendChild(ch); el.appendChild(cell);
    });
    el._text = text;
  }
  function diff(a, b) { return b.split('').map(function (c, i) { return a[i] !== c; }); }
  function setFlap(el, which) {           // which: 'from' | 'to', no animation
    var from = el.getAttribute('data-from') || el.getAttribute('data-to'), to = el.getAttribute('data-to');
    if (which === 'to') buildFlap(el, to, diff(from, to)); else buildFlap(el, from, null);
  }
  var LETTERS = 'abcdefghijklmnopqrstuvwxyz';
  function seq(a, b) {                     // the characters a cell passes through on its way from a to b
    if (/\d/.test(a) && /\d/.test(b)) { var out = [], x = +a; while (x !== +b) { x = (x + 1) % 10; out.push(String(x)); } return out.length ? out : [b]; }
    if (/[a-zA-Z]/.test(b)) { var up = b === b.toUpperCase(), i = Math.floor(Math.random() * 20), o = []; for (var k = 0; k < 3; k++) { var c = LETTERS[(i + k * 5) % 26]; o.push(up ? c.toUpperCase() : c); } o.push(b); return o; }
    return [b];
  }
  function flipCell(cell, chars, step, alive) {
    var ch = cell.firstChild, i = 0;
    (function next() {
      if (!alive() || i >= chars.length) return;
      var c = chars[i++];
      if (!ch.animate) { ch.textContent = c; return next(); }
      var out = ch.animate([{ transform: 'scaleY(1)' }, { transform: 'scaleY(0.04)' }], { duration: step, easing: 'ease-in' });
      out.onfinish = function () {
        if (!alive()) return;
        ch.textContent = c;
        var inn = ch.animate([{ transform: 'scaleY(0.04)' }, { transform: 'scaleY(1)' }], { duration: step, easing: 'ease-out' });
        inn.onfinish = next;
      };
    })();
  }
  function flapTo(el, to, alive, opts) {  // animate differing cells to `to`; mark them hot
    opts = opts || {};
    var cur = el._text || '', cells = $$('.cell', el), delay = 0;
    to.split('').forEach(function (c, i) {
      if (!cells[i] || (cur[i] === c && !opts.all)) return;
      var cell = cells[i];
      setTimeout(function () {
        if (!alive()) return;
        if (opts.hot !== false) cell.classList.add('hot');
        flipCell(cell, seq(cur[i] || ' ', c), opts.step || 70, alive);
      }, delay);
      delay += opts.stagger == null ? 90 : opts.stagger;
    });
    el._text = to; var sr = $('.vh', el); if (sr) sr.textContent = to;
  }
  $$('.flap').forEach(function (el) { setFlap(el, 'to'); });

  /* ---------------- demos ---------------- */
  var paused = false, demos = [];
  function Demo(el, def) {
    var self = this; this.el = el; this.def = def; this.gen = 0; this.inView = false; this.running = false;
    this.alive = function (g) { return function () { return self.gen === g && self.running; }; };
    demos.push(this);
  }
  Demo.prototype.allowed = function () { return this.inView && !paused && !document.hidden && !reduced.matches; };
  Demo.prototype.sync = function () {
    if (this.allowed()) { if (!this.running) this.start(); }
    else if (this.running || paused || reduced.matches) this.stop();
  };
  Demo.prototype.stop = function () { this.running = false; this.gen++; this.def.still(this.el); };
  Demo.prototype.start = function () {
    var self = this, g = ++this.gen; this.running = true;
    var alive = this.alive(g);
    var sleep = function (ms) { return new Promise(function (res) { setTimeout(function () { if (alive()) res(); }, ms); }); };
    (function loop() {
      if (!alive()) return;
      self.def.reset(self.el);
      self.def.play(self.el, sleep, alive).then(function () { if (alive()) loop(); });
    })();
  };

  /* hero: the deck does its three things. Collect, see what moved, share. */
  var heroWord = $('#heroWord');
  var heroEl = $('#demoHero');
  var HERO_URL = 'https://data.giss.nasa.gov/gistemp/';
  function heroLog(el, key) {              // key: the active line; null = everything done (the still)
    var hit = false;
    $$('.hlog li', el).forEach(function (li) {
      var me = li.getAttribute('data-s') === key;
      li.classList.toggle('act', me);
      li.classList.toggle('done', key === null || (!me && !hit && key !== ''));
      if (me) hit = true;
    });
  }
  function heroField(el, text) { $('.field', el).classList.toggle('typing', text !== null); $('.typed', el).textContent = text || ''; }
  if (heroEl) new Demo(heroEl, {
    still: function (el) {                 // all three states at once
      var sh = $('.c-share', el);
      heroField(el, null); $('.slot', el).classList.add('filled');
      $('.c-moved', el).classList.add('on'); setFlap($('.c-moved .flap', el), 'to');
      sh.classList.add('drafted', 'open'); sh.classList.remove('hit', 'sent');
      heroLog(el, null); if (heroWord) setFlap(heroWord, 'to');
    },
    reset: function (el) {
      heroField(el, null); $('.slot', el).classList.remove('filled');
      $('.c-moved', el).classList.remove('on'); setFlap($('.c-moved .flap', el), 'from');
      $('.c-share', el).classList.remove('drafted', 'open', 'hit', 'sent');
      heroLog(el, '');
    },
    play: async function (el, sleep, alive) {
      var fl = $('.c-moved .flap', el), sh = $('.c-share', el);
      heroLog(el, 'collect');                                   // 23:58 a link becomes a card
      await sleep(500);
      heroField(el, '');
      await sleep(220);
      heroField(el, HERO_URL);
      await sleep(650);
      heroField(el, null); $('.slot', el).classList.add('filled');
      await sleep(900);
      heroLog(el, 'moved');                                     // 06:14 the value flips
      await sleep(200);
      flapTo(fl, fl.getAttribute('data-to'), alive);
      if (heroWord) flapTo(heroWord, 'update.', alive, { all: true, stagger: 55, step: 55 });
      await sleep(520);
      $('.c-moved', el).classList.add('on');
      await sleep(1100);
      heroLog(el, 'share');                                     // 06:42 the post is drafted; you send it
      sh.classList.add('drafted');
      await sleep(600);
      sh.classList.add('open');
      await sleep(1700);
      sh.classList.add('hit');
      await sleep(280);
      sh.classList.remove('hit'); sh.classList.add('sent');
      await sleep(3800);
    }
  });

  /* collect: paste a link, it becomes a card */
  var URL_ = 'https://data.giss.nasa.gov/gistemp/';
  var colEl = $('#demoCollect');
  if (colEl) new Demo(colEl, {
    still: function (el) { $('.slot', el).classList.add('filled'); $('.field', el).classList.remove('typing'); $('.typed', el).textContent = ''; $('[data-count]', el).textContent = '15'; $('[data-tracked]', el).textContent = '10'; $('.enter', el).classList.remove('hit'); },
    reset: function (el) { $('.slot', el).classList.remove('filled'); $('.field', el).classList.remove('typing'); $('.typed', el).textContent = ''; $('[data-count]', el).textContent = '14'; $('[data-tracked]', el).textContent = '9'; $('.enter', el).classList.remove('hit'); },
    play: async function (el, sleep) {
      var typed = $('.typed', el), field = $('.field', el), key = $('.enter', el);
      await sleep(1300);
      field.classList.add('typing');
      await sleep(350);
      typed.textContent = URL_;                       // a paste lands all at once
      await sleep(900);
      key.classList.add('hit');
      await sleep(260);
      key.classList.remove('hit'); field.classList.remove('typing'); typed.textContent = '';
      $('.slot', el).classList.add('filled'); $('[data-count]', el).textContent = '15'; $('[data-tracked]', el).textContent = '10';
      await sleep(6200);
    }
  });

  /* see what moved: three cards flip, one page changed */
  var mvEl = $('#demoMoved');
  function mvSet(el, on) {
    $$('[data-step]', el).forEach(function (n) { n.classList.toggle('on', on); });
    $$('.wall .flap', el).forEach(function (f) { setFlap(f, on ? 'to' : 'from'); });
    $('[data-mv]', el).textContent = on ? '3' : '0'; $('[data-pc]', el).textContent = on ? '1' : '0';
  }
  if (mvEl) new Demo(mvEl, {
    still: function (el) { mvSet(el, true); },
    reset: function (el) { mvSet(el, false); },
    play: async function (el, sleep, alive) {
      await sleep(1200);
      for (var s = 1; s <= 4; s++) {
        var card = $('.wall [data-step="' + s + '"]', el), row = $('.overnight [data-step="' + s + '"]', el);
        $$('.flap', card).forEach(function (f) { flapTo(f, f.getAttribute('data-to'), alive); });
        await sleep(s === 4 ? 100 : 620);
        card.classList.add('on'); row.classList.add('on');
        if (s < 4) $('[data-mv]', el).textContent = String(s); else $('[data-pc]', el).textContent = '1';
        await sleep(1000);
      }
      await sleep(6000);
    }
  });

  if ('IntersectionObserver' in window) {
    var io = new IntersectionObserver(function (es) {
      es.forEach(function (e) { var dm = demos.filter(function (x) { return x.el === e.target; })[0]; if (dm) { dm.inView = e.isIntersecting; dm.sync(); } });
    }, { threshold: 0.35 });
    demos.forEach(function (dm) { io.observe(dm.el); });
  }
  function syncAll() { demos.forEach(function (dm) { dm.sync(); }); }
  document.addEventListener('visibilitychange', syncAll);
  var motionBtn = $('#motion');
  function setReduced() { root.classList.toggle('no-motion', reduced.matches); root.classList.toggle('anim', !reduced.matches && 'IntersectionObserver' in window); syncAll(); }
  if (reduced.addEventListener) reduced.addEventListener('change', setReduced);
  setReduced();
  if (motionBtn) motionBtn.addEventListener('click', function () {
    paused = !paused;
    motionBtn.setAttribute('aria-pressed', String(paused));
    $('span', motionBtn).textContent = paused ? 'Play' : 'Pause';
    syncAll();
  });

  /* ---------------- timeline: reveal, spine, current year ---------------- */
  var stops = $$('.stop'), cols = $('.cols'), ybYear = $('#ybYear'), ybName = $('#ybName');
  if ('IntersectionObserver' in window) {
    var seen = new IntersectionObserver(function (es) {
      es.forEach(function (e) { if (e.isIntersecting) { e.target.classList.add('seen'); seen.unobserve(e.target); } });
    }, { rootMargin: '0px 0px -12% 0px', threshold: 0.08 });
    stops.forEach(function (s) { seen.observe(s); });
  } else stops.forEach(function (s) { s.classList.add('seen'); });

  var ticking = false, lastNow = null;
  function onScroll() {
    ticking = false;
    if (!cols || !stops.length) return;
    var mid = window.innerHeight * 0.42;
    var now = stops[0];
    stops.forEach(function (s) {
      var passed = s.getBoundingClientRect().top + 33 < mid;
      s.classList.toggle('passed', passed);
      if (passed) now = s;
    });
    if (now !== lastNow) {
      if (lastNow) lastNow.classList.remove('is-now');
      now.classList.add('is-now'); lastNow = now;
      if (ybYear) { ybYear.textContent = now.getAttribute('data-year'); ybName.textContent = now.getAttribute('data-name'); }
    }
  }
  function req() { if (!ticking) { ticking = true; requestAnimationFrame(onScroll); } }
  window.addEventListener('scroll', req, { passive: true });
  window.addEventListener('resize', req);
  onScroll();

  /* a column that is taller than the window sticks by its bottom edge instead of its top,
     so neither column leaves a blank stretch beside the other */
  var inners = $$('.cols .inner');
  function stick() {
    var bar = 48, top = bar + 52, vh = window.innerHeight;
    inners.forEach(function (n) { n.style.top = Math.min(top, vh - n.offsetHeight - 28) + 'px'; });
  }
  stick();
  window.addEventListener('resize', stick);
  window.addEventListener('load', stick);
  if (document.fonts && document.fonts.ready) document.fonts.ready.then(stick);
  if ('ResizeObserver' in window) { var ro = new ResizeObserver(stick); inners.forEach(function (n) { ro.observe(n); }); }

  /* ---------------- fast: 150 cards, filtered as you type ---------------- */
  (function () {
    var wall = $('#tiny'), q = $('#q'), qn = $('#qn'), qms = $('#qms'); if (!wall || !q) return;
    var IND = ['co2', 'gdp', 'population', 'inflation', 'jobs', 'life-exp', 'sea-ice', 'temp', 'energy', 'trade', 'debt', 'wages', 'rainfall', 'births', 'housing'];
    var ALSO = { co2: 'carbon emissions', jobs: 'unemployment employment', 'life-exp': 'life-expectancy', temp: 'temperature', housing: 'house-prices', inflation: 'cpi prices' };
    var REG = ['world', 'us', 'uk', 'eu', 'china', 'india', 'brazil', 'japan', 'kenya', 'germany'];
    var HOST = ['data.worldbank.org', 'ourworldindata.org', 'gml.noaa.gov', 'datahub.io', 'ec.europa.eu', 'fred.stlouisfed.org', 'data.un.org'];
    var r = rng(11), html = '', n = 0;
    IND.forEach(function (ind, a) {
      REG.forEach(function (reg, b) {
        var mine = (n % 7) === 3, mv = (n % 23) === 5 || (ind === 'co2' && reg === 'world');
        var host = mine ? 'github.com/you' : HOST[(a * 3 + b) % HOST.length];
        var y = 10 + r() * 6, slope = (r() - 0.35) * 0.9, path = '';
        for (var i = 0; i < 12; i++) { y = Math.max(2, Math.min(16, y - slope + (r() - 0.5) * 4)); path += (i ? 'L' : 'M') + (i * 5.2 + 1).toFixed(1) + ' ' + y.toFixed(1); }
        html += '<div class="t' + (mine ? ' mine' : '') + (mv ? ' mv' : '') + '" data-k="' + ind + ' ' + (ALSO[ind] || '') + ' ' + reg + ' ' + host + (mine ? ' yours' : ' tracked') + (mv ? ' moved' : '') + '" title="' + ind + ' · ' + reg + ' · ' + host + '"><svg viewBox="0 0 60 18" preserveAspectRatio="none" aria-hidden="true"><path d="' + path + '"/></svg><b>' + ind + '</b><span>' + reg + '</span></div>';
        n++;
      });
    });
    wall.innerHTML = html + '<p class="tiny-none" hidden>Nothing on this deck matches. Paste a link to pin it.</p>';
    var cards = $$('.t', wall), keys = cards.map(function (c) { return c.getAttribute('data-k'); }), none = $('.tiny-none', wall);
    function filter() {
      var t0 = performance.now(), terms = q.value.toLowerCase().trim().split(/\s+/).filter(Boolean), shown = 0;
      for (var i = 0; i < cards.length; i++) {
        var ok = true;
        for (var j = 0; j < terms.length; j++) if (keys[i].indexOf(terms[j]) < 0) { ok = false; break; }
        cards[i].hidden = !ok; if (ok) shown++;
      }
      none.hidden = shown > 0;
      qn.textContent = shown;
      qms.textContent = terms.length ? Math.max(0.1, performance.now() - t0).toFixed(1) + ' ms' : '';
      $$('.chips button').forEach(function (b) { b.setAttribute('aria-pressed', String(!!b.getAttribute('data-q') && b.getAttribute('data-q') === q.value.trim())); });
    }
    q.addEventListener('input', filter);
    $$('.chips button').forEach(function (b) { b.addEventListener('click', function () { q.value = b.getAttribute('data-q'); filter(); }); });
  })();

  /* ---------------- draft post: it never sends from a web page ---------------- */
  (function () {
    var send = $('#send'), state = $('#postState'), ta = $('#caption'); if (!send) return;
    send.addEventListener('click', function () {
      var to = $$('#post fieldset input:checked').map(function (i) { return i.nextElementSibling.textContent; });
      state.textContent = to.length ? 'In the app, that goes to ' + to.join(' and ') + '. Nothing sent from this page.' : 'Pick somewhere to send it.';
    });
    if (ta) ta.addEventListener('keydown', function (e) { if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) { e.preventDefault(); send.click(); } });
  })();

  /* ---------------- platform name on the download buttons ---------------- */
  (function () {
    var p = ((navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || '').toLowerCase();
    var os = /win/.test(p) ? 'win' : /linux|x11/.test(p) && !/android/.test(navigator.userAgent.toLowerCase()) ? 'linux' : 'mac';
    var NAME = { mac: 'Mac', win: 'Windows', linux: 'Linux' };
    var others = ['mac', 'win', 'linux'].filter(function (k) { return k !== os; }).map(function (k) { return NAME[k]; });
    $$('[data-os]').forEach(function (e) { e.textContent = NAME[os]; });
    $$('[data-os-note]').forEach(function (e) { e.textContent = 'Also for ' + others.join(' and ') + '. Free.'; });
    var row = $('.dl');
    if (row) {
      $$('.btn', row).forEach(function (b) { var mine = b.getAttribute('data-plat') === os; b.classList.toggle('primary', mine); b.textContent = (mine ? 'Download for ' : '') + NAME[b.getAttribute('data-plat')]; if (mine) row.insertBefore(b, row.firstChild); });
    }
  })();
})();
