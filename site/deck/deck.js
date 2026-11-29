// The deck: one fixed camera on a rack of cards receding from the viewer, as in the
// first build, now telling the product story. A link is pasted and becomes a card;
// a filter brings forward what moved overnight and one value flips; that card opens
// into a drafted post that gets sent. Plain DOM so type stays crisp; every moving
// part animates transform or opacity only.
(function () {
  "use strict";

  // ---------- small page behaviours ----------
  // The page is one frozen morning (2 March 2027, checked 06:42): no live clock.
  var ua = navigator.userAgent, os = document.getElementById("os"), also = document.getElementById("also");
  if (os && !/iPhone|iPad|Android/.test(ua)) {
    if (/Windows/.test(ua)) { os.textContent = "Windows"; also.textContent = "Also for Mac and Linux. Free."; }
    else if (/Linux|X11/.test(ua)) { os.textContent = "Linux"; also.textContent = "Also for Mac and Windows. Free."; }
  }

  // ---------- data ----------
  var stage = document.getElementById("stage");
  if (!stage) return;

  // A few big cards rather than a wall of tiny ones: the front rows must read (title, value, host).
  var TOTAL = 168, PITCH = 66, SHOWN = 11, TILT = 44;
  var CO2_TITLE = "CO<sub>2</sub> at Mauna Loa", CO2_URL = "https://gml.noaa.gov/ccgg/trends/";

  // The front of the deck is written by hand; the depth behind it is generated.
  // t: title, h: host, v: value, a: age, k: sparkline kind, y: yours, img: historic plate
  var FRONT = [
    { t: "Global temperature anomaly", h: "datahub.io", v: "+1.29 °C", a: "4d", k: "up" },
    { t: "World GDP", h: "imf.org", v: "", a: "6h", k: "bars", mv: "new year 2026", mx: " · +2.1%" },
    { t: "Arctic sea ice minimum", y: 1, v: "4.28 M km²", a: "13d", k: "down" },
    { t: "Brent crude", h: "eia.gov", v: "$71.40", a: "1d", k: "walk" },
    { t: "Causes of mortality, army in the East", h: "F. Nightingale", a: "1858", img: "img/nightingale-thumb.jpg" },
    { t: "EV sales by market", y: 1, v: "+20%", a: "2d", k: "bars" },
    { t: "UK rents index", h: "ons.gov.uk", v: "", a: "1w", k: "up", mv: "page changed", mx: " 05:50", q: 1 },
    { t: "US inflation, CPI", h: "bls.gov", v: "2.9%", a: "5d", k: "walk" },
    { t: "Solar module prices", h: "ourworldindata.org", v: "$0.11/W", a: "1w", k: "down" },
    { t: "World population", h: "population.un.org", v: "8.30 bn", a: "3w", k: "up" },
    { t: "City and rural population, Georgia", h: "W. E. B. Du Bois", a: "1900", img: "img/dubois-thumb.jpg" },
    { t: "Palmer penguins", h: "allisonhorst.github.io", v: "344 rows", a: "1w", k: "dots" },
    { t: "Gold price", h: "datahub.io", v: "$2,612", a: "1d", k: "walk" },
    { t: "Birth rates", y: 1, v: "1.52", a: "20d", k: "down" },
    { t: "Wheat prices", h: "fao.org", v: "$238/t", a: "9d", k: "walk" },
    { t: "Heat and cold deaths", y: 1, v: "", a: "13d", k: "bars" }
  ];
  var MORE = ("airport-codes bond-yields-us-10y commodity-prices corruption-perceptions-index country-codes cpi-by-country " +
    "currency-codes education-us employment-us eu-emissions-trading-system exchange-rates expenditure-on-research " +
    "finance-vix gdp-uk gdp-us geo-countries gini-index glacier-mass-balance house-prices-uk house-prices-us imf-weo " +
    "interest-rates language-codes natural-gas-prices oil-prices pharmaceutical-drug-spending population-city " +
    "s-and-p-500 sea-level-rise un-locode world-cities co2-fossil-global co2-fossil-by-nation atmospheric-methane " +
    "ocean-heat-content renewable-share-by-country electricity-mix-europe coal-plant-retirements battery-pack-prices " +
    "wind-capacity-installed heat-pump-sales forest-area-change wildfire-burned-area life-expectancy child-mortality " +
    "fertility-rate median-age-by-country urban-population-share literacy-rate years-of-schooling " +
    "extreme-poverty-headcount income-share-top-1 working-hours trade-openness container-freight-rates " +
    "shipping-traffic-suez rice-prices fertiliser-prices food-price-index meat-supply-per-person crop-yields-cereal " +
    "fish-stocks-status uk-rail-punctuality london-air-quality nhs-waiting-times us-housing-starts us-jobless-claims " +
    "us-yield-curve fed-balance-sheet ecb-deposit-rate euro-area-inflation bitcoin-price-daily semiconductor-sales " +
    "internet-users mobile-subscriptions arxiv-submissions patent-grants-by-office startup-funding-rounds " +
    "nobel-laureates olympic-medals-by-nation marathon-world-records earthquakes-m6-plus volcanic-eruptions " +
    "hurricane-tracks-atlantic river-discharge-thames groundwater-levels-india antibiotic-resistance " +
    "vaccination-coverage measles-cases malaria-deaths tb-incidence air-passengers-by-route flight-delays-eu " +
    "road-deaths bicycle-counts-paris metro-ridership book-sales-by-genre film-box-office museum-visitors " +
    "languages-endangered library-loans election-turnout parliament-seats-women press-freedom-index " +
    "refugee-population asylum-decisions minimum-wage-by-country union-membership gender-pay-gap remote-work-share " +
    "copper-prices lithium-prices carbon-price-eu-ets steel-production cement-emissions aviation-fuel-use " +
    "rail-freight-volumes port-throughput-rotterdam uk-energy-mix nuclear-output-france hydro-reservoir-levels " +
    "drought-index-europe coral-bleaching-events bird-population-index bee-colony-counts plastic-waste-exports " +
    "recycling-rates water-stress-by-basin air-quality-delhi school-enrolment teacher-pay-index " +
    "student-debt-us rent-to-income-ratio homelessness-counts food-bank-use life-satisfaction").split(" ");
  var HOSTS = ["datahub.io", "ourworldindata.org", "github.com", "data.gov.uk", "ember-energy.org", "eia.gov",
    "datahub.io", "worldbank.org", "ec.europa.eu", "fred.stlouisfed.org", "datahub.io", "who.int"];
  var AGES = ["2d", "5d", "1w", "3w", "2mo", "4h", "9d", "6w", "1d", "3mo"];
  var KINDS = ["walk", "up", "down", "bars", "walk", "step", "up", "walk", "dots", "down"];
  var CAPS = { uk: "UK", us: "US", eu: "EU", gdp: "GDP", cpi: "CPI", imf: "IMF", weo: "WEO", nhs: "NHS", ecb: "ECB",
    tb: "TB", ev: "EV", co2: "CO<sub>2</sub>", ets: "ETS", vix: "VIX", un: "UN", "10y": "10y" };

  // Values for the generated cards a filter is likely to bring to the front.
  var VALS = { "oil-prices": "$68.20", "natural-gas-prices": "$3.14", "copper-prices": "$9,410/t", "lithium-prices": "$11.2k/t",
    "rice-prices": "$412/t", "fertiliser-prices": "$372/t", "bitcoin-price-daily": "$94,210", "battery-pack-prices": "$98/kWh",
    "food-price-index": "124.6", "house-prices-uk": "£271k", "house-prices-us": "$418k", "carbon-price-eu-ets": "€71.30",
    "commodity-prices": "101.3", "gdp-uk": "+0.3%", "uk-rail-punctuality": "86.1%", "uk-energy-mix": "44% wind",
    "co2-fossil-global": "37.8 Gt", "co2-fossil-by-nation": "212 rows", "airport-codes": "9,300 rows",
    "bond-yields-us-10y": "4.21%", "corruption-perceptions-index": "180 rows", "country-codes": "249 rows" };

  var seed = 11;
  function rnd() { seed = (seed * 16807) % 2147483647; return seed / 2147483647; }
  function title(slug) {
    return slug.split("-").map(function (w, i) {
      return CAPS[w] || (i === 0 ? w.charAt(0).toUpperCase() + w.slice(1) : w);
    }).join(" ");
  }

  // Tiny thumbnails: a different plausible chart shape per card.
  function spark(kind) {
    var W = 46, H = 28, n = 14, i, d = "", y, v = 0.5;
    if (kind === "bars") {
      for (i = 0; i < 9; i++) { y = 5 + rnd() * 17; d += "M" + (3 + i * 4.6).toFixed(1) + " " + (H - 3) + "v-" + y.toFixed(1) + "h3v" + y.toFixed(1) + "z"; }
      return '<path class="f" d="' + d + '"/>';
    }
    if (kind === "dots") {
      for (i = 0; i < 16; i++) { var x = 4 + rnd() * 37; y = H - 5 - (x / 46) * 14 - rnd() * 6; d += "M" + x.toFixed(1) + " " + y.toFixed(1) + "h1.6v1.6h-1.6z"; }
      return '<path class="f" d="' + d + '"/>';
    }
    for (i = 0; i < n; i++) {
      var drift = kind === "up" ? 0.05 : kind === "down" ? -0.05 : 0;
      v = Math.max(0.08, Math.min(0.92, v + drift + (rnd() - 0.5) * (kind === "walk" ? 0.3 : 0.14)));
      if (i === 0) v = kind === "up" ? 0.2 : kind === "down" ? 0.8 : 0.5;
      var px = (3 + i * (W - 6) / (n - 1)).toFixed(1), py = (H - 4 - v * (H - 8)).toFixed(1);
      d += kind === "step" && i ? "H" + px + "V" + py : (i ? "L" : "M") + px + " " + py;
    }
    return '<path d="' + d + '"/>';
  }

  // Mauna Loa: annual means (NOAA GML) carried forward at the recent rate, plus the seasonal cycle.
  var ANN = [[1960, 316.9], [1965, 320.0], [1970, 325.7], [1975, 331.1], [1980, 338.8], [1985, 346.4], [1990, 354.4],
    [1995, 360.8], [2000, 369.7], [2005, 379.8], [2010, 390.1], [2015, 401.0], [2020, 414.2], [2024, 424.6], [2027.12, 426.5]];
  function trend(t) {
    for (var i = 1; i < ANN.length; i++) if (t <= ANN[i][0]) {
      var a = ANN[i - 1], b = ANN[i];
      return a[1] + (b[1] - a[1]) * (t - a[0]) / (b[0] - a[0]);
    }
    return ANN[ANN.length - 1][1];
  }
  var T0 = 1960, T1 = 2027.12, CW = 520, CH = 170, PX = 496, LO = 300, HI = 450;
  function co2(t) { return trend(t) + 3.3 * Math.sin(2 * Math.PI * (t - 0.1)); }
  function cx(t) { return (t - T0) / (T1 - T0) * PX; }
  function cy(v) { return CH - (v - LO) / (HI - LO) * CH; }
  (function () {
    var d = "", t;
    for (t = T0; t < T1; t += 1 / 12) d += (d ? "L" : "M") + cx(t).toFixed(1) + " " + cy(co2(t)).toFixed(1);
    d += "L" + cx(T1).toFixed(1) + " " + cy(426.9).toFixed(1);
    document.getElementById("chartLine").setAttribute("d", d);
    var dot = document.querySelector(".post .dot");
    dot.style.left = (cx(T1) / CW * 100) + "%";
    dot.style.top = (cy(426.9) / CH * 100) + "%";
  })();
  function co2Spark() {
    var d = "";
    for (var t = T0; t <= T1; t += 2) d += (d ? "L" : "M") + (3 + (t - T0) / (T1 - T0) * 40).toFixed(1) + " " + (25 - (trend(t) - 310) / 125 * 21).toFixed(1);
    return '<path d="' + d + '"/>';
  }

  var items = FRONT.map(function (f) { return f; });
  MORE.forEach(function (slug, i) {
    var yours = rnd() < 0.24;
    items.push({ t: title(slug), key: slug.replace(/-/g, " "), h: HOSTS[i % HOSTS.length], y: yours ? 1 : 0, v: VALS[slug] || "", a: AGES[Math.floor(rnd() * AGES.length)], k: KINDS[i % KINDS.length] });
  });
  // The card a pasted link turns into: the thread the whole story follows.
  var card = { t: CO2_TITLE, key: "co2 at mauna loa atmospheric", h: "gml.noaa.gov", v: "426.5 ppm", a: "now", extra: true, mv: "moved", mx: " 06:14" };
  items.unshift(card);

  // ---------- DOM ----------
  var plane = document.getElementById("plane");
  var barLabel = document.getElementById("barLabel"), barText = document.getElementById("barText"), barCount = document.getElementById("barCount");
  var capLine = document.getElementById("capLine"), ticks = document.querySelectorAll("#rail span");
  var tCards = document.getElementById("tCards"), tPost = document.getElementById("tPost"), tPostWrap = document.getElementById("tPostWrap"), sClock = document.getElementById("sClock");
  var post = document.getElementById("post"), postCap = document.getElementById("postCap");
  var send = document.getElementById("send"), sendText = document.getElementById("sendText");
  var pauseBtn = document.getElementById("pause");
  var wide = window.matchMedia("(min-width: 1000px)");
  var still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  var L = (SHOWN + 4) * PITCH;
  plane.style.height = L + "px";
  plane.style.transformOrigin = "50% " + L + "px";

  function chip(it) { return it.mv + '<span class="x">' + it.mx + "</span>"; }
  function plain(html) { return html.replace(/<[^>]+>/g, ""); }
  items.forEach(function (it) {
    it.key = (it.key || plain(it.t)).toLowerCase();
    var el = document.createElement("div");
    el.className = "strip off" + (it.extra ? " new" : "");
    el.innerHTML = '<div class="in"><span class="th">' +
      (it.img ? '<img src="' + it.img + '" alt="" loading="eager">' : '<svg viewBox="0 0 46 28" preserveAspectRatio="none">' + (it.extra ? co2Spark() : spark(it.k)) + "</svg>") +
      '</span><span class="nm"><span class="n"></span><span class="s' + (it.y ? " y" : "") + '"></span></span><span class="v"></span><span class="a"></span>' +
      (it.mv ? '<span class="chg' + (it.q ? " q" : "") + '"></span>' : "") + "</div>";
    var c = el.firstChild.children;
    it.el = el; it.th = c[0]; it.n = c[1].children[0]; it.s = c[1].children[1]; it.vEl = c[2]; it.aEl = c[3]; it.chg = c[4];
    it.n.innerHTML = it.t;
    it.vEl.textContent = it.v || "";
    it.s.textContent = it.y ? "yours" : it.h;
    it.aEl.textContent = it.a;
    if (it.chg) it.chg.innerHTML = chip(it);
    if (it.mv && !it.extra) el.classList.add("moved");
    plane.appendChild(el);
  });

  // ---------- state and render ----------
  var state = { query: "", extra: true, post: false };
  var FLAGS = { moved: "mv", yours: "y" };

  function matcher(q) {
    if (!q) return null;
    for (var word in FLAGS) if (word.indexOf(q) === 0) return (function (f) { return function (it) { return !!it[f]; }; })(FLAGS[word]);
    return function (it) { return it.key.indexOf(q) !== -1; };
  }
  function esc(s) { return s.replace(/&/g, "&amp;").replace(/</g, "&lt;"); }
  function mark(it, q) {
    if (it.q0 === q || it.locked) return;
    it.q0 = q;
    var i = q ? it.key.indexOf(q) : -1, p = plain(it.t);
    // Titles containing markup (CO2) are left unmarked rather than risk splitting a tag.
    it.n.innerHTML = i < 0 || p !== it.t ? it.t : esc(p.slice(0, i)) + "<mark>" + esc(p.slice(i, i + q.length)) + "</mark>" + esc(p.slice(i + q.length));
  }

  // Nearest card sits at the plane's bottom edge; the rest recede behind it.
  // Matches come to the front, everything else stays in the deck, dimmed.
  function render() {
    var q = state.query, m = matcher(q), front = [], back = [];
    items.forEach(function (it) {
      if (it.extra && !state.extra) { it.el.classList.add("off"); return; }
      (!m || m(it) ? front : back).push(it);
    });
    var hits = m ? front.length : 0, hl = q;
    for (var word in FLAGS) if (q && word.indexOf(q) === 0) hl = "";
    front.concat(back).forEach(function (it, p) {
      var slot = p + (m && p >= hits ? 1 : 0), on = slot < SHOWN && !(it.extra && state.post);
      it.el.classList.toggle("off", !on);
      it.el.classList.toggle("dim", !!m && p >= hits);
      it.el.classList.toggle("hit", !!m && p < hits);
      it.el.style.transform = "translateY(" + (L - (Math.min(slot, SHOWN) + 1) * PITCH) + "px)";
      // Depth: the front rows are solid, the back of the deck fades out.
      it.el.style.setProperty("--f", slot < 4 ? 1 : Math.max(0.16, 1 - (slot - 3) * 0.115).toFixed(2));
      if (on) mark(it, hl);
    });
    var near = stage.offsetHeight - (wide.matches ? 104 : 80);
    plane.style.transform = "translate3d(0," + (near - L) + "px,0) rotateX(" + TILT + "deg)";
    plane.classList.toggle("back", state.post);
    var n = TOTAL - (state.extra ? 0 : 1);
    barCount.textContent = m ? hits + " of " + n : n + " cards";
    tCards.textContent = n;
  }

  function say(step, text, time) {
    capLine.textContent = text;
    sClock.textContent = time;
    sClock.parentNode.classList.toggle("pre", step === 0);
    for (var i = 0; i < ticks.length; i++) ticks[i].classList.toggle("on", i === step);
  }
  function setCard(o) {            // o: {url, moved, value}
    card.locked = !!o.url;
    card.n.classList.toggle("url", !!o.url);
    card.n.innerHTML = o.url ? "gml.noaa.gov/ccgg/trends" : CO2_TITLE;
    card.th.classList.toggle("wait", !!o.url);
    card.vEl.textContent = o.url ? "" : o.value || "426.5 ppm";
    card.s.textContent = o.url ? "reading…" : "gml.noaa.gov";
    card.aEl.textContent = "now";
    card.chg.innerHTML = o.checking ? "checking…" : chip(card);
    card.chg.classList.toggle("q", !!o.checking);
    card.el.classList.toggle("moved", !!(o.moved || o.checking));
    card.el.classList.remove("drop");
  }
  function setPosted(done) {
    tPost.textContent = done ? "posted" : "post ready";
    tPostWrap.classList.toggle("done", !!done);
    send.classList.toggle("done", !!done);
    send.classList.remove("press");
    sendText.textContent = done ? "posted 06:43" : "send";
  }
  var CAPTION = "CO₂ at Mauna Loa: 426.9 ppm in February, up from 426.5 in January. It was 317 in 1960.";
  var capHTML = CAPTION.replace(/₂/g, "<sub>2</sub>");
  function setCaption(n) {         // first n characters, with the subscript kept as markup
    postCap.innerHTML = n >= CAPTION.length ? capHTML : esc(CAPTION.slice(0, n)).replace(/₂/g, "<sub>2</sub>");
  }
  // Every scene starts from a known state, so cancelling one mid-way leaks nothing.
  function reset(o) {
    o = o || {};
    setCard({ moved: o.moved, value: o.moved ? "426.9 ppm" : "426.5 ppm" });
    setPosted(false);
    if (!o.post) { post.classList.remove("open", "draw"); setCaption(0); }
    barLabel.textContent = "search or paste"; barText.textContent = "";
    state = { query: "", extra: o.extra !== false, post: !!o.post };
  }

  // Cancellable timeline: starting a new playlist rejects every pending wait.
  var run = 0;
  function wait(ms) {
    var id = run;
    return new Promise(function (res, rej) {
      setTimeout(function () { id === run ? res() : rej("cancel"); }, ms);
    });
  }
  async function type(text, ms, each) {
    barLabel.textContent = "";
    for (var i = 1; i <= text.length; i++) {
      barText.textContent = text.slice(0, i);
      if (each) each(text.slice(0, i));
      await wait(ms);
    }
  }
  async function flipTo(el, values) {
    for (var i = 0; i < values.length; i++) {
      el.classList.remove("flip"); void el.offsetWidth;
      el.textContent = values[i];
      el.classList.add("flip");
      await wait(150);
    }
    el.classList.remove("flip");
  }
  async function cut(fn) {          // a quick dip so a rewind reads as a cut, not a glitch
    plane.classList.add("cut"); await wait(150);
    fn(); render(); await wait(60);
    plane.classList.remove("cut");
  }

  var scenes = {
    overview: async function () {
      reset({ moved: true }); render();
      say(-1, "Everything you follow, on one deck.", "06:42");
      await wait(2600);
    },
    collect: async function () {
      await cut(function () { reset({ extra: false }); });
      say(0, "Paste a link. It becomes a card.", "23:58");
      await wait(600);
      await type(CO2_URL, 34);
      await wait(420);
      barText.textContent = ""; barLabel.textContent = "search or paste";
      setCard({ url: true });
      state.extra = true; render();
      card.el.classList.add("drop");
      await wait(900);
      setCard({});
      card.el.classList.add("hit");
      await wait(2300);
    },
    moved: async function () {
      if (!state.extra || card.locked) await cut(function () { reset(); }); else { reset(); render(); }
      say(1, "Overnight, three cards moved.", "06:14");
      await wait(500);
      setCard({ checking: true });
      await type("moved", 80, function (q) { state.query = q; render(); });
      await wait(700);
      await flipTo(card.vEl, ["426.6 ppm", "426.7 ppm", "426.8 ppm", "426.9 ppm"]);
      setCard({ moved: true, value: "426.9 ppm" });
      await wait(3000);
    },
    share: async function () {
      reset({ moved: true }); render();
      say(2, "The post is already drafted. You send it.", "06:42");
      await wait(900);
      state.post = true; render();
      post.classList.add("open");
      await wait(260);
      post.classList.add("draw");
      await wait(700);
      for (var i = 2; i <= CAPTION.length; i += 2) { setCaption(i); await wait(16); }
      setCaption(CAPTION.length);
      await wait(1500);
      send.classList.add("press");
      await wait(170);
      setPosted(true); sClock.textContent = "06:43";
      await wait(2200);
      post.classList.remove("open", "draw");
      state.post = false; render();
      await wait(500);
    },
    fast: async function () {
      reset({ moved: true }); render();
      say(3, "Filter as you type.", "06:42");
      var words = ["price", "uk", "co2"];
      for (var w = 0; w < words.length; w++) {
        await wait(700);
        await type(words[w], 130, function (q) { state.query = q; render(); });
        await wait(1900);
        state.query = ""; barText.textContent = ""; barLabel.textContent = "search or paste"; render();
      }
      await wait(500);
    },
    yours: async function () {
      reset({ moved: true }); render();
      say(4, "Your own data, in the same deck.", "06:42");
      await wait(600);
      await type("yours", 90, function (q) { state.query = q; render(); });
      await wait(3600);
      state.query = ""; barText.textContent = ""; barLabel.textContent = "search or paste"; render();
      await wait(900);
    }
  };

  var lists = {
    all: ["overview", "collect", "moved", "share"], overview: ["overview"],
    collect: ["collect"], moved: ["moved"], share: ["share"], fast: ["fast"], yours: ["yours"]
  };
  var current = "all", playing = false, userPaused = false, onScreen = true;
  function play(name, force) {
    if (still || userPaused || (name === current && playing && !force)) { current = name; return; }
    current = name; playing = true;
    var list = lists[name];
    ++run;
    plane.classList.remove("cut");   // a scene cancelled mid-cut must not leave the deck hidden
    (async function () {
      try { for (;;) for (var i = 0; i < list.length; i++) await scenes[list[i]](); }
      catch (e) { if (e !== "cancel") throw e; }
    })();
  }
  function pause() { ++run; playing = false; }

  window.addEventListener("resize", render);

  // Reduced motion: no loop. Each section shows the composed end state of its scene.
  function stillFrame(name) {
    if (name === "collect") { reset({}); say(0, "Paste a link. It becomes a card.", "23:58"); barLabel.textContent = ""; barText.textContent = CO2_URL; card.el.classList.add("hit"); }
    else if (name === "share") {
      reset({ moved: true, post: true }); post.classList.add("open", "draw"); setCaption(CAPTION.length);
      say(2, "The post is already drafted. You send it.", "06:42");
    }
    else if (name === "fast") { reset({ moved: true }); state.query = "price"; barLabel.textContent = ""; barText.textContent = "price"; say(3, "Filter as you type.", "06:42"); }
    else if (name === "yours") { reset({ moved: true }); state.query = "yours"; barLabel.textContent = ""; barText.textContent = "yours"; say(4, "Your own data, in the same deck.", "06:42"); }
    else if (name === "all" || name === "overview") { reset({ moved: true }); say(-1, "Everything you follow, on one deck.", "06:42"); }
    else { reset({ moved: true }); state.query = "moved"; barLabel.textContent = ""; barText.textContent = "moved"; say(1, "Overnight, three cards moved.", "06:14"); }
    render();
  }

  // On wide screens the deck is pinned, so the section of the log being read drives the scene:
  // whichever section crosses a reading line 40% down the window. The hero loops through the
  // whole story, and only while the hero is the section on that line. The set of sections on
  // the line is kept and re-read on every change, so scrolling back and forth cannot leave a
  // stale scene playing. On narrow screens the deck sits under the hero and plays the loop.
  var secs = [].slice.call(document.querySelectorAll("[data-scene]")), shown = null;
  function pick() {
    var name = wide.matches ? null : "all";
    if (!name) secs.forEach(function (s) { if (s.inLine) name = s.getAttribute("data-scene"); });
    if (!name) return;                       // above the hero or in the footer: keep the last scene
    if (!still) play(name);
    else if (name !== shown) { shown = name; stillFrame(name); }
  }
  var sections = new IntersectionObserver(function (entries) {
    entries.forEach(function (e) { e.target.inLine = e.isIntersecting; });
    pick();
  }, { rootMargin: "-40% 0px -59% 0px" });
  secs.forEach(function (s) { sections.observe(s); });
  wide.addEventListener("change", function () { render(); pick(); });

  if (still) { shown = "all"; stillFrame("all"); return; }

  pauseBtn.addEventListener("click", function () {
    userPaused = !userPaused;
    pauseBtn.textContent = userPaused ? "[ play ]" : "[ pause ]";
    pauseBtn.setAttribute("aria-pressed", String(userPaused));
    stage.classList.toggle("paused", userPaused);
    if (userPaused) pause(); else if (onScreen && !document.hidden) play(current, true);
  });

  // Only animate while the deck is on screen and the tab is visible.
  new IntersectionObserver(function (entries) {
    onScreen = entries[0].isIntersecting;
    if (onScreen && !document.hidden) { if (!playing) play(current, true); } else pause();
  }).observe(stage);
  document.addEventListener("visibilitychange", function () {
    if (document.hidden) pause(); else if (onScreen) play(current, true);
  });

  reset({ moved: true }); render();
  play("all", true);
})();
