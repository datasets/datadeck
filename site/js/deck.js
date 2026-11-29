// The deck: one continuous animation of the offer, seen from one fixed camera.
// A rack of strips (one per dataset) recedes from the viewer. Searching brings
// matches to the front, one changes state, a pasted link becomes a strip, and
// that strip opens into a draft post. Plain DOM so type stays crisp.
//
// Flowershow page script for /index.md (copied from site/app/deck.js, the reference build).
// It can run many times in one tab (in-site navigation), so: wrapped in a function,
// bails out if the reader has already left, and cleans up its listeners, observers and
// timeline on "flowershow:page-leave". https://flowershow.app/docs/reference/page-scripts
(function () {
  "use strict";
  if (document.currentScript && !document.currentScript.isConnected) return;
  // Find page elements by id, tolerating a "user-content-" prefix if the renderer adds one.
  function $(id) { return document.getElementById(id) || document.getElementById("user-content-" + id); }

  var NAMES = ("airport-codes bond-yields-us-10y cash-surrender-value co2-ppm commodity-prices " +
    "corruption-perceptions-index country-codes country-list cpi currency-codes dac-and-crs-code-lists " +
    "education-us employment-us eu-emissions-trading-system exchange-rates expenditure-on-research " +
    "finance-vix fips-10-4 gdp gdp-uk gdp-us geo-countries geo-nuts-administrative-boundaries gini-index " +
    "glacier-mass-balance global-temp gold-prices house-prices-uk house-prices-us imf-weo inflation " +
    "interest-rates investor-flow-of-funds-us language-codes media-types nasdaq-listings natural-gas " +
    "nyse-other-listings oil-prices pharmaceutical-drug-spending population population-city " +
    "population-growth-estimates s-and-p-500 s-and-p-500-companies sea-level-rise top-level-domain-names " +
    "un-locode unece-units-of-measure world-cities co2-fossil-global co2-fossil-by-nation " +
    "arctic-sea-ice-extent atmospheric-methane ocean-heat-content renewable-share-by-country " +
    "electricity-mix-europe coal-plant-retirements battery-pack-prices solar-module-prices " +
    "wind-capacity-installed ev-sales-by-market heat-pump-sales forest-area-change wildfire-burned-area " +
    "life-expectancy child-mortality fertility-rate median-age-by-country urban-population-share " +
    "literacy-rate years-of-schooling extreme-poverty-headcount income-share-top-1 working-hours " +
    "trade-openness container-freight-rates shipping-traffic-suez wheat-prices rice-prices " +
    "fertiliser-prices food-price-index meat-supply-per-person crop-yields-cereal fish-stocks-status " +
    "uk-rail-punctuality uk-rents-index london-air-quality nhs-waiting-times us-housing-starts " +
    "us-jobless-claims us-yield-curve fed-balance-sheet ecb-deposit-rate euro-area-inflation " +
    "bitcoin-price-daily semiconductor-sales internet-users mobile-subscriptions arxiv-submissions " +
    "patent-grants-by-office rd-spending-by-firm startup-funding-rounds nobel-laureates " +
    "olympic-medals-by-nation premier-league-results marathon-world-records earthquakes-m6-plus " +
    "volcanic-eruptions hurricane-tracks-atlantic river-discharge-thames groundwater-levels-india " +
    "antibiotic-resistance vaccination-coverage measles-cases malaria-deaths tb-incidence " +
    "air-passengers-by-route flight-delays-eu road-deaths bicycle-counts-paris metro-ridership " +
    "book-sales-by-genre film-box-office museum-visitors languages-endangered library-loans " +
    "election-turnout parliament-seats-women press-freedom-index refugee-population asylum-decisions " +
    "minimum-wage-by-country union-membership gender-pay-gap remote-work-share").split(" ");

  var SRC = ["github", "factory", "~/data", "github", "factory", "github"];
  var FOUND = ["ourworldindata.org", "gapminder.org", "data.gov.uk", "ember-energy.org", "eia.gov"];
  var AGE = ["2d", "5d", "1w", "3w", "2mo", "4h", "9d", "6w", "1d", "3mo"];
  var GLYPH = { live: "●", review: "◐", draft: "○", found: "+" };
  var PITCH = 34, SHOWN = 48, TILT = 50;

  var stage = $("stage");
  if (!stage || stage.getAttribute("data-deck") === "on") return;
  stage.setAttribute("data-deck", "on");
  var plane = $("plane");
  var barLabel = $("barLabel");
  var barText = $("barText");
  var barCount = $("barCount");
  var capLine = $("capLine");
  var ticks = $("rail").querySelectorAll("span");
  var post = $("postCard");
  var postCap = $("postCap");
  var wide = window.matchMedia("(min-width: 980px)");
  var still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  // The one real chart: Mauna Loa annual mean CO2, ppm (NOAA GML).
  var CO2 = [[1960, 316.9], [1965, 320.0], [1970, 325.7], [1975, 331.1], [1980, 338.8], [1985, 346.4], [1990, 354.4],
    [1995, 360.8], [2000, 369.7], [2005, 379.8], [2010, 390.1], [2015, 401.0], [2020, 414.2], [2024, 424.6]];
  function chartPath(w, h, x0, y0) {
    return CO2.map(function (p, i) {
      var x = x0 + (p[0] - 1960) / 64 * w, y = y0 - (p[1] - 300) / 130 * h;
      return (i ? "L" : "M") + x.toFixed(1) + " " + y.toFixed(1);
    }).join(" ");
  }
  $("chartLine").setAttribute("d", chartPath(492, 118, 14, 132));

  // Deterministic variety so every load looks the same.
  var seed = 7;
  function rnd() { seed = (seed * 16807) % 2147483647; return seed / 2147483647; }

  var items = NAMES.map(function (name, i) {
    var r = rnd(), st = r < 0.5 ? "live" : r < 0.68 ? "review" : r < 0.86 ? "draft" : "found";
    var src = st === "found" ? FOUND[i % FOUND.length] : SRC[i % SRC.length];
    if (name === "co2-ppm") { st = "review"; src = "github"; }
    return { name: name, st: st, src: src, age: AGE[Math.floor(rnd() * AGE.length)] };
  });
  var TOTAL = items.length;
  // The strip a pasted link turns into. Hidden until the Found scene.
  var FOUND_URL = "gml.noaa.gov/ccgg/trends";
  var FOUND_TITLE = "Trends in atmospheric CO₂";
  var found = { name: FOUND_URL, st: "found", src: "gml.noaa.gov", age: "now", extra: true };
  items.unshift(found);

  var L = (SHOWN + 4) * PITCH;
  plane.style.height = L + "px";
  plane.style.transformOrigin = "50% " + L + "px";

  items.forEach(function (it) {
    var el = document.createElement("div");
    el.className = "strip off" + (it.extra ? " new" : "");
    el.innerHTML = '<span class="g"></span><span class="n"></span><span class="s"></span><span class="a"></span>' +
      (it.extra ? '<svg class="spark" viewBox="0 0 46 17"><path d="' + chartPath(44, 14, 1, 18) +
        '" fill="none" stroke="#aa4169" stroke-width="1.5"/></svg>' : "");
    it.el = el;
    it.g = el.children[0]; it.n = el.children[1]; it.s = el.children[2]; it.a = el.children[3];
    it.g.textContent = GLYPH[it.st];
    it.n.textContent = it.name;
    it.s.textContent = it.src;
    it.a.textContent = it.age;
    plane.appendChild(el);
  });
  var co2 = items.filter(function (it) { return it.name === "co2-ppm"; })[0];

  var state = { query: "", extra: false, post: false };

  function esc(s) { return s.replace(/&/g, "&amp;").replace(/</g, "&lt;"); }

  // Nearest strip sits at the plane's bottom edge; the rest recede behind it.
  // Matches come to the front, everything else stays in the deck, dimmed.
  function render() {
    var q = state.query, front = [], back = [];
    items.forEach(function (it) {
      if (it.extra) { if (state.extra) front.unshift(it); else it.el.classList.add("off"); return; }
      (!q || it.name.indexOf(q) !== -1 ? front : back).push(it);
    });
    var hits = q ? front.length : 0;
    front.concat(back).forEach(function (it, p) {
      var slot = p + (q && p >= hits ? 1 : 0), on = slot < SHOWN && !(it.extra && state.post);
      it.el.classList.toggle("off", !on);
      it.el.classList.toggle("dim", !!q && p >= hits);
      it.el.classList.toggle("hit", !!q && p < hits);
      if (!on) return;
      it.el.style.transform = "translateY(" + (L - (slot + 1) * PITCH) + "px)";
      if (!it.extra && it.q !== q) {
        var i = q ? it.name.indexOf(q) : -1;
        it.n.innerHTML = i < 0 ? esc(it.name)
          : esc(it.name.slice(0, i)) + "<mark>" + esc(q) + "</mark>" + esc(it.name.slice(i + q.length));
        it.q = q;
      }
    });
    var near = stage.offsetHeight - (wide.matches ? 108 : 78);
    plane.style.transform = "translate3d(0," + (near - L) + "px,0) rotateX(" + TILT + "deg)";
    plane.classList.toggle("back", state.post);
    barCount.textContent = q ? hits + " of " + TOTAL : (TOTAL + (state.extra ? 1 : 0)) + " items";
  }

  function say(step, text) {
    capLine.textContent = text;
    for (var i = 0; i < ticks.length; i++) ticks[i].classList.toggle("on", i === step);
  }
  function setStatus(it, st, age) {
    it.g.textContent = GLYPH[st];
    it.a.textContent = age;
  }
  // Every scene starts from a known state, so cancelling one mid-way leaks nothing.
  function reset(extra, resolved, postOpen) {
    co2.el.classList.remove("flash");
    setStatus(co2, "review", "5d");
    found.n.textContent = resolved ? FOUND_TITLE : FOUND_URL;
    found.el.classList.toggle("has-spark", !!resolved);
    if (!postOpen) { post.classList.remove("open", "draw"); postCap.textContent = ""; }
    barLabel.textContent = "Search"; barText.textContent = "";
    state = { query: "", extra: !!extra, post: !!postOpen };
  }

  // Cancellable timeline: starting a new playlist rejects every pending wait.
  var run = 0;
  function wait(ms) {
    var id = run;
    return new Promise(function (res, rej) {
      setTimeout(function () { id === run ? res() : rej("cancel"); }, ms);
    });
  }

  var CAPTION = "CO₂ at Mauna Loa: 317 ppm in 1960, 425 ppm in 2024.";
  var scenes = {
    overview: async function () {
      reset(); render();
      say(0, "Everything you care about, in one deck.");
      await wait(1500);
    },
    filter: async function () {
      say(0, "One box finds anything.");
      var word = "co2";
      for (var i = 1; i <= word.length; i++) {
        state.query = word.slice(0, i);
        barText.textContent = state.query;
        render();
        await wait(i === word.length ? 1300 : 170);
      }
    },
    status: async function () {
      say(0, "See where your own work stands.");
      await wait(350);
      setStatus(co2, "live", "now");
      co2.el.classList.add("flash");
      await wait(1100);
      co2.el.classList.remove("flash");
      await wait(700);
    },
    found: async function () {
      reset(); render();
      barLabel.textContent = "Paste a link";
      say(1, "Paste a link. It becomes a card.");
      await wait(700);
      barText.textContent = "https://" + FOUND_URL + "/";
      await wait(550);
      barText.textContent = "";
      state.extra = true;
      render();
      await wait(600);
      found.n.textContent = FOUND_TITLE;
      found.el.classList.add("has-spark");
      await wait(1500);
    },
    post: async function () {
      reset(true, true); render();
      say(2, "Share it, if you want.");
      await wait(500);
      state.post = true; render();
      post.classList.add("open");
      await wait(200);
      post.classList.add("draw");
      await wait(900);
      postCap.textContent = CAPTION;
      await wait(2300);
      post.classList.remove("open", "draw");
      postCap.textContent = "";
      state.post = false; render();
      await wait(300);
    }
  };

  var lists = {
    all: ["overview", "filter", "status", "found", "post"],
    mine: ["overview", "filter", "status"],
    found: ["found"],
    post: ["post"]
  };
  var current = "all", playing = false;
  function play(name, force) {
    if (still || (name === current && playing && !force)) return;
    current = name; playing = true;
    var list = lists[name];
    ++run;
    (async function () {
      try { for (;;) for (var i = 0; i < list.length; i++) await scenes[list[i]](); }
      catch (e) { if (e !== "cancel") throw e; }
    })();
  }
  function pause() { ++run; playing = false; }

  window.addEventListener("resize", render);

  // Leaving the page (in-site navigation): stop the timeline and drop every global hook.
  var cleanups = [function () { window.removeEventListener("resize", render); }];
  document.addEventListener("flowershow:page-leave", function () {
    pause();
    cleanups.forEach(function (fn) { fn(); });
  }, { once: true });

  // Reduced motion: no loop. Each section shows the end state of its scene.
  function stillFrame(name) {
    if (name === "found") { reset(true, true); say(1, "Paste a link. It becomes a card."); }
    else if (name === "post") { reset(true, true, true); post.classList.add("open", "draw"); postCap.textContent = CAPTION; say(2, "Share it, if you want."); }
    else { reset(); state.query = "co2"; barText.textContent = "co2"; say(0, "One box finds anything."); }
    render();
  }

  // On wide screens the deck is pinned, so each section of the page drives its own scene.
  var sections = new IntersectionObserver(function (entries) {
    entries.forEach(function (e) {
      if (!e.isIntersecting || !wide.matches) return;
      var name = e.target.getAttribute("data-scene");
      if (!name) return;                       // later sections hold the last scene
      if (still) stillFrame(name); else play(name);
    });
  }, { rootMargin: "-45% 0px -45% 0px" });
  stage.closest(".dd-home").querySelectorAll(".words > section").forEach(function (s) { sections.observe(s); });
  function onWide() { render(); if (!wide.matches) play("all"); }
  wide.addEventListener("change", onWide);
  cleanups.push(function () { sections.disconnect(); wide.removeEventListener("change", onWide); });

  if (still) { stillFrame("mine"); return; }

  // Only animate while the deck is on screen and the tab is visible.
  var onScreen = true;
  var view = new IntersectionObserver(function (entries) {
    onScreen = entries[0].isIntersecting;
    if (onScreen && !document.hidden) { if (!playing) play(current, true); } else pause();
  });
  view.observe(stage);
  function onVisibility() { if (document.hidden) pause(); else if (onScreen) play(current, true); }
  document.addEventListener("visibilitychange", onVisibility);
  cleanups.push(function () { view.disconnect(); document.removeEventListener("visibilitychange", onVisibility); });

  play("all", true);
})();
