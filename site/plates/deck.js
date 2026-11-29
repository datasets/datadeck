// DataDeck launch page. No dependencies.
// 1. Split-flap tiles.  2. The hero deck: a looping, pausable timeline of three scenes
// (collect, see what moved, share).  3. The "Moved overnight" board flips when it scrolls
// into view.  4. The wall: a real filter-as-you-type demo.  5. Download label per platform.
// 6. The vertical rule between the years inks in as you scroll down through time.
// No clock is read anywhere: every date on the page is the story date, 2 March 2027.
//
// The HTML ships as the composed still (every state visible). With motion allowed, the
// script rewinds to the start and plays; with prefers-reduced-motion it leaves the still.
(function () {
  "use strict";

  var reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var canAnimate = !reduced && "animate" in Element.prototype && "IntersectionObserver" in window;
  function $(s, r) { return (r || document).querySelector(s); }
  function $$(s, r) { return [].slice.call((r || document).querySelectorAll(s)); }

  /* ---------- 1. split-flap tiles ---------- */

  // Turn "426.9" into one tile per character. The whole value stays readable to
  // assistive tech through aria-label.
  function buildFlaps(el) {
    var text = el.textContent;
    el.setAttribute("aria-label", text.trim());
    if (!el.hasAttribute("data-to")) el.setAttribute("data-to", text);
    el.textContent = "";
    text.split("").forEach(function (ch) {
      var b = document.createElement("b"), i = document.createElement("i");
      b.setAttribute("aria-hidden", "true");
      if (ch === "." || ch === ":") b.className = "pt";
      i.textContent = ch;
      b.appendChild(i);
      el.appendChild(b);
    });
  }
  function tileChar(b) { return b.firstChild.textContent; }

  // One flap turning over: the tile tips away, the character changes, it lands.
  function flipTile(b, ch, half) {
    var i = b.firstChild;
    if (!canAnimate) { i.textContent = ch; return Promise.resolve(); }
    half = half || 90;
    return b.animate([{ transform: "rotateX(0deg)" }, { transform: "rotateX(-90deg)" }],
      { duration: half, easing: "ease-in" }).finished.then(function () {
      i.textContent = ch;
      return b.animate([{ transform: "rotateX(90deg)" }, { transform: "rotateX(0deg)" }],
        { duration: half, easing: "ease-out" }).finished;
    });
  }

  // Roll a digit tile through the values in between, as a real board does (5, 6, 7, 8, 9).
  function rollTile(b, to) {
    var from = tileChar(b), a = parseInt(from, 10), z = parseInt(to, 10), p = Promise.resolve();
    if (isNaN(a) || isNaN(z) || a === z) return from === to ? p : flipTile(b, to);
    var n = a;
    function next() { n = (n + 1) % 10; return String(n); }
    do {
      p = p.then(function () { return flipTile(b, next(), 70); });
      a = (a + 1) % 10;
    } while (a !== z);
    return p;
  }

  function setFlaps(el, text) {
    $$("b", el).forEach(function (b, k) { b.firstChild.textContent = text.charAt(k); });
  }
  function flipFlaps(el, text) {
    return Promise.all($$("b", el).map(function (b, k) {
      var ch = text.charAt(k);
      return tileChar(b) === ch ? null : rollTile(b, ch);
    }));
  }

  $$(".flaps").forEach(buildFlaps);

  /* ---------- 2. the hero deck ---------- */

  var deck = $("#deck");
  if (deck) heroDeck();

  function heroDeck() {
    var paste = $("#paste"), typed = $(".typed", paste), steps = $("#steps");
    var stepEls = $$("li[data-step]", steps), co2 = $("#co2flaps");
    var pp = $("#pp");
    var URL_TEXT = "https://data.giss.nasa.gov/gistemp/";
    var STATES = ["is-added", "is-co2", "is-gdp", "is-slip", "is-sent", "is-posted"];
    var CANCEL = {};
    var gen = 0, inView = false, userPaused = false, bars = [];

    if (!canAnimate) return;            // leave the composed still

    function playing() { return inView && !userPaused && !document.hidden; }

    // A wait that only counts time while the deck is on screen and not paused.
    function wait(ms) {
      var my = gen;
      return new Promise(function (resolve, reject) {
        var left = ms, last = performance.now();
        function tick(now) {
          if (my !== gen) return reject(CANCEL);
          if (playing()) left -= Math.min(now - last, 100);
          last = now;
          if (left <= 0) resolve(); else requestAnimationFrame(tick);
        }
        requestAnimationFrame(tick);
      });
    }
    function syncBars() {
      bars.forEach(function (a) { if (a.playState !== "finished") { if (playing()) a.play(); else a.pause(); } });
    }

    // Name the step in the caption and run its progress rule.
    function step(n, ms) {
      stepEls.forEach(function (li) { li.classList.toggle("on", +li.getAttribute("data-step") === n); });
      var a = $(".prog", stepEls[n - 1]).animate(
        [{ transform: "scaleX(0)" }, { transform: "scaleX(1)" }], { duration: ms, fill: "forwards", easing: "linear" });
      bars.push(a);
      if (!playing()) a.pause();
    }

    function reset() {
      deck.classList.add("no-anim");
      STATES.forEach(function (c) { deck.classList.remove(c); });
      setFlaps(co2, co2.getAttribute("data-from"));
      typed.textContent = "";
      paste.classList.remove("has-text", "enter");
      bars.forEach(function (a) { a.cancel(); });
      bars = [];
      stepEls.forEach(function (li) { li.classList.remove("on"); });
      void deck.offsetWidth;
      deck.classList.remove("no-anim");
    }

    // Scene 1. A link is typed into the paste field; the vacant cell becomes card No. 010.
    async function sceneCollect() {
      step(1, 4700);
      await wait(600);
      paste.classList.add("has-text");
      for (var k = 1; k <= URL_TEXT.length; k++) {
        typed.textContent = URL_TEXT.slice(0, k);
        await wait(36);
      }
      await wait(380);
      paste.classList.add("enter");
      await wait(240);
      paste.classList.remove("enter", "has-text");
      typed.textContent = "";
      deck.classList.add("is-added");
      await wait(2200);
    }

    // Scene 2. Two sources changed overnight: CO2 rolls 426.5 to 426.9, then GDP gains 2026.
    async function sceneMoved() {
      step(2, 5600);
      await wait(500);
      deck.classList.add("is-co2");
      await wait(260);
      await flipFlaps(co2, co2.getAttribute("data-to"));
      await wait(1700);
      deck.classList.add("is-gdp");
      await wait(2300);
    }

    // Scene 3. The GDP card opens its drafted post; one keystroke sends it; it is stamped.
    async function sceneShare() {
      step(3, 5400);
      await wait(400);
      deck.classList.add("is-slip");
      await wait(2500);
      deck.classList.add("is-sent");
      await wait(280);
      deck.classList.add("is-posted");
      await wait(320);
      deck.classList.remove("is-sent");
      await wait(1900);
    }

    // Rest, dim, rewind.
    async function sceneRest() {
      await wait(500);
      deck.classList.add("is-resetting");
      await wait(420);
      reset();
      deck.classList.remove("is-resetting");
      await wait(700);
    }

    async function loop() {
      var my = ++gen;
      try {
        while (my === gen) {
          await sceneCollect();
          await sceneMoved();
          await sceneShare();
          await sceneRest();
        }
      } catch (e) { if (e !== CANCEL) throw e; }
    }

    steps.classList.remove("all");
    deck.classList.add("animating");
    pp.hidden = false;
    reset();

    new IntersectionObserver(function (entries) {
      inView = entries[0].isIntersecting;
      syncBars();
    }, { threshold: 0.25 }).observe(deck);
    document.addEventListener("visibilitychange", syncBars);

    pp.addEventListener("click", function () {
      userPaused = !userPaused;
      pp.setAttribute("aria-pressed", String(userPaused));
      pp.lastElementChild.textContent = userPaused ? "Play" : "Pause";
      syncBars();
    });

    loop();
  }

  /* ---------- 3. the "Moved overnight" board ---------- */

  (function board() {
    var el = $("#board");
    if (!el || !canAnimate) return;
    var rows = $$(".row.is-on", el);
    rows.forEach(function (r) {
      var now = $(".now .flaps", r);
      r.classList.remove("is-on");
      r.classList.add("wait");
      setFlaps(now, now.getAttribute("data-from"));
    });
    var io = new IntersectionObserver(function (entries) {
      if (!entries[0].isIntersecting) return;
      io.disconnect();
      rows.forEach(function (r, k) {
        setTimeout(function () {
          var now = $(".now .flaps", r);
          r.classList.add("is-on");
          r.classList.remove("wait");
          flipFlaps(now, now.getAttribute("data-to"));
        }, 500 + k * 650);
      });
    }, { threshold: 0.6 });
    io.observe(el);
  })();

  /* ---------- 4. the wall ---------- */

  (function wall() {
    var tiles = $("#tiles"), q = $("#q"), count = $("#count");
    if (!tiles) return;
    var N = window.matchMedia("(max-width: 760px)").matches ? 40 : 84;

    var SINGLES = [
      ["CO₂ at Mauna Loa", "gml.noaa.gov"], ["Global temperature anomaly", "data.giss.nasa.gov"],
      ["Arctic sea ice extent", "nsidc.org"], ["Sea level rise", "climate.nasa.gov"],
      ["Brent crude prices", "eia.gov"], ["Gold prices", "github.com/you", 1], ["Atmospheric methane", "gml.noaa.gov"],
      ["Ocean heat content", "ncei.noaa.gov"], ["Glacier mass balance", "wgms.ch"], ["S&P 500", "github.com/you", 1],
      ["Fed balance sheet", "fred.stlouisfed.org"], ["ECB deposit rate", "ecb.europa.eu"],
      ["Earthquakes, M6 and up", "usgs.gov"], ["Atlantic hurricane tracks", "nhc.noaa.gov"],
      ["Palmer penguins", "github.com"], ["Nobel laureates", "nobelprize.org"], ["arXiv submissions", "arxiv.org"],
      ["Container freight rates", "unctad.org"], ["Wheat prices", "fao.org"], ["Food price index", "fao.org"],
      ["Battery pack prices", "ourworldindata.org"], ["Solar module prices", "ourworldindata.org"],
      ["Country codes", "github.com/you", 1], ["Airport codes", "github.com/you", 1]
    ];
    var KINDS = [
      ["CO₂ emissions", "ourworldindata.org"], ["GDP growth", "data.worldbank.org"], ["population", "population.un.org"],
      ["life expectancy", "data.worldbank.org"], ["inflation, CPI", "fred.stlouisfed.org"], ["unemployment", "ilo.org"],
      ["house prices", "oecd.org"], ["electricity mix", "ember-energy.org"], ["child mortality", "childmortality.org"],
      ["fertility rate", "population.un.org"], ["measles cases", "who.int"], ["road deaths", "who.int"],
      ["EV sales", "iea.org"], ["solar capacity", "irena.org"], ["minimum wage", "ilo.org"], ["election turnout", "idea.int"],
      ["rents index", "oecd.org"], ["energy prices", "iea.org"]
    ];
    var PLACES = ["World", "US", "UK", "India", "China", "Brazil", "Nigeria", "Germany", "Japan", "France", "Kenya", "Mexico", "EU"];

    var seed = 23;
    function rnd() { seed = (seed * 16807) % 2147483647; return seed / 2147483647; }

    var items = [], seen = {};
    for (var i = 0; items.length < N; i++) {
      var it;
      if (i % 6 === 0 && i / 6 < SINGLES.length) {
        var s = SINGLES[i / 6];
        it = { t: s[0], h: s[1], mine: !!s[2] };
      } else {
        var k = KINDS[(i * 7) % KINDS.length], p = PLACES[(i * 5 + (i >> 3)) % PLACES.length];
        it = { t: p + " " + k[0], h: k[1], mine: false };
        if (i % 17 === 4) { it.h = "github.com/you"; it.mine = true; }
      }
      if (seen[it.t]) continue;
      seen[it.t] = 1;
      it.hay = (it.t + " " + it.h + (it.mine ? " mine yours" : "")).toLowerCase().replace(/₂/g, "2");
      items.push(it);
    }

    function spark() {
      var bars = rnd() < 0.22, d = "", v = 5 + rnd() * 14, drift = (rnd() - 0.45) * 3;
      for (var x = 0; x <= 11; x++) {
        v = Math.max(2, Math.min(22, v + drift + (rnd() - 0.5) * 9));
        d += bars ? "M" + (4 + x * 8.3).toFixed(1) + " 23V" + (24 - v).toFixed(1)
          : (x ? "L" : "M") + (2 + x * 8.7).toFixed(1) + " " + (24 - v).toFixed(1);
      }
      return '<svg viewBox="0 0 100 24" preserveAspectRatio="none" aria-hidden="true"><path d="' + d +
        '" fill="none" stroke="#121211" stroke-width="' + (bars ? 3.2 : 1.1) + '" vector-effect="non-scaling-stroke"/></svg>';
    }
    function esc(s) { return s.replace(/&/g, "&amp;"); }

    tiles.innerHTML = items.map(function (it) {
      return '<div class="tile" role="listitem">' + spark() + "<span>" + esc(it.t) + "</span><small>" +
        (it.mine ? '<i class="yours-mark"></i>' : "") + it.h + "</small></div>";
    }).join("");
    var els = $$(".tile", tiles);

    function filter() {
      var t0 = performance.now();
      var words = q.value.toLowerCase().replace(/₂/g, "2").split(/\s+/).filter(Boolean), n = 0;
      for (var j = 0; j < items.length; j++) {
        var ok = true;
        for (var w = 0; w < words.length; w++) if (items[j].hay.indexOf(words[w]) < 0) { ok = false; break; }
        els[j].classList.toggle("off", !ok);
        if (ok) n++;
      }
      var ms = performance.now() - t0;
      count.innerHTML = "<b>" + n + "</b> of " + items.length + " cards" +
        (words.length ? " &middot; " + (ms < 0.1 ? "under 0.1" : ms.toFixed(1)) + " ms" : "");
    }
    q.addEventListener("input", filter);
    filter();

    // Show it working once, unless the reader got there first.
    if (!canAnimate) return;
    var touched = false, demo = "prices";
    ["focus", "pointerdown", "keydown"].forEach(function (ev) {
      q.addEventListener(ev, function () {
        if (!touched) { touched = true; if (q.value) { q.value = ""; filter(); } }
      });
    });
    var io = new IntersectionObserver(function (entries) {
      if (!entries[0].isIntersecting) return;
      io.disconnect();
      var k = 0;
      (function type() {
        if (touched) return;
        if (k < demo.length) { q.value = demo.slice(0, ++k); filter(); setTimeout(type, 190); }
        else setTimeout(function () { if (!touched) { q.value = ""; filter(); } }, 2600);
      })();
    }, { threshold: 0.7 });
    io.observe($("#wall"));
  })();

  /* ---------- 5. download label per platform ---------- */

  (function platform() {
    var uad = navigator.userAgentData;
    var p = ((uad && uad.platform) || navigator.platform || "") + " " + navigator.userAgent;
    var os = /Android|iPhone|iPad/i.test(p) ? "mac" : /Win/i.test(p) ? "win" : /Linux|X11|CrOS/i.test(p) ? "linux" : "mac";
    var NAME = { mac: "Mac", win: "Windows", linux: "Linux" };
    var others = ["mac", "win", "linux"].filter(function (o) { return o !== os; }).map(function (o) { return NAME[o]; });
    $$("[data-dl-label]").forEach(function (el) { el.textContent = "Download for " + NAME[os]; });
    $$("[data-dl-also]").forEach(function (el) { el.textContent = "Also for " + others.join(" and ") + ". Free."; });
    $$("[data-os]").forEach(function (a) { a.classList.toggle("alt", a.getAttribute("data-os") !== os); });
  })();

  /* ---------- 6. time runs down the page ---------- */

  (function time() {
    var stops = $$(".stop");
    if (!stops.length || !canAnimate) return;     // without JS or motion the rule is simply ink
    document.documentElement.classList.add("js-time");
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) {
        if (e.isIntersecting) { e.target.classList.add("seen"); io.unobserve(e.target); }
      });
    }, { rootMargin: "0px 0px -30% 0px" });
    stops.forEach(function (s) { io.observe(s); });
  })();
})();
