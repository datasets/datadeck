// DataDeck site, version 4. Three small behaviours: the hero's rotating plates, the charts in the
// pictures, and the motion that explains (a link becoming a card, a value changing, a live filter).
(function () {
  "use strict";
  var still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  function $(id) { return document.getElementById(id); }

  // ---------- download button names the visitor's system ----------
  var ua = navigator.userAgent, os = $("os"), also = $("also");
  if (os && !/iPhone|iPad|Android/.test(ua)) {
    if (/Windows/.test(ua)) { os.textContent = "Windows"; also.textContent = "Also for Mac and Linux. Free."; }
    else if (/Linux|X11/.test(ua)) { os.textContent = "Linux"; also.textContent = "Also for Mac and Windows. Free."; }
  }

  // ---------- hero: one plate at a time ----------
  (function () {
    var hero = $("hero"), imgs = $("plate").querySelectorAll("img"), caps = $("caps").children, ticks = $("ticks").children;
    var at = 0, timer = null, held = false, EVERY = 7000;
    function show(i) {
      at = (i + imgs.length) % imgs.length;
      for (var k = 0; k < imgs.length; k++) {
        imgs[k].classList.toggle("on", k === at);
        caps[k].classList.toggle("on", k === at);
        if (k === at) ticks[k].setAttribute("aria-current", "true"); else ticks[k].removeAttribute("aria-current");
      }
      // Fetch the next plate ahead of its turn so the cross-fade never shows a blank.
      var next = imgs[(at + 1) % imgs.length];
      if (next.loading === "lazy") next.loading = "eager";
    }
    function stop() { clearInterval(timer); timer = null; }
    function start() { stop(); if (!still && !held && !document.hidden) timer = setInterval(function () { show(at + 1); }, EVERY); }
    [].forEach.call(ticks, function (t, i) { t.addEventListener("click", function () { show(i); start(); }); });
    function hold(on) { return function () { held = on; on ? stop() : start(); }; }
    hero.addEventListener("mouseenter", hold(true));
    hero.addEventListener("mouseleave", hold(false));
    hero.addEventListener("focusin", hold(true));
    hero.addEventListener("focusout", hold(false));
    document.addEventListener("visibilitychange", start);
    show(0); start();
  })();

  // ---------- charts: small, plain, drawn here so every thumbnail matches ----------
  var seed = 7;
  function rnd() { seed = (seed * 16807) % 2147483647; return seed / 2147483647; }
  function line(n, f, W, H) {
    var d = "";
    for (var i = 0; i < n; i++) d += (i ? "L" : "M") + (i / (n - 1) * W).toFixed(1) + " " + (H - f(i / (n - 1)) * H).toFixed(1);
    return d;
  }
  var W = 100, H = 50;
  var shapes = {
    co2: function () { return '<path d="' + line(60, function (t) { return .12 + .7 * t * t * .6 + .42 * t * .6 + .035 * Math.sin(t * 60); }, W, H) + '"/>'; },
    temp: function () { seed = 3; return '<path d="' + line(70, function (t) { return .2 + .55 * t * t + (rnd() - .5) * .16; }, W, H) + '"/>'; },
    ice: function () { seed = 5; return '<path d="' + line(60, function (t) { return .8 - .5 * t + (rnd() - .5) * .22; }, W, H) + '"/>'; },
    pop: function () {
      var f = function (t) { return .08 + .82 / (1 + Math.exp(-(t - .5) * 6)); };
      var a = line(30, function (t) { return f(t * .62); }, W * .62, H);
      var b = "", i; for (i = 0; i <= 14; i++) { var t = .62 + i / 14 * .38; b += (i ? "L" : "M") + (t * W).toFixed(1) + " " + (H - f(t) * H).toFixed(1); }
      return '<path d="' + a + '"/><path class="d" d="' + b + '"/>';
    },
    gdp: function () {
      var v = [3.3, 3.4, 3.5, 3.4, 2.8, 3.4, 3.3, 2.6, -2.9, 6.3, 3.3, 2.9, 2.8, 2.6, 2.1], d = "", z = H * .68, bw = W / v.length;
      v.forEach(function (x, i) { var h = x * 4.6; d += "M" + (i * bw + 1).toFixed(1) + " " + z + "v" + (-h).toFixed(1) + "h" + (bw - 2).toFixed(1) + "v" + h.toFixed(1) + "z"; });
      return '<path class="f" d="' + d + '"/>';
    },
    steps: function () {
      var d = "M0 " + (H * .85), y = H * .85;
      [.2, .38, .5, .68, .82].forEach(function (x) { y -= H * .14; d += "H" + (x * W) + "V" + y.toFixed(1); });
      return '<path d="' + d + "H" + W + '"/>';
    }
  };
  [].forEach.call(document.querySelectorAll("svg[data-c]"), function (svg) {
    var kind = svg.getAttribute("data-c");
    if (kind === "co2big") return;
    svg.setAttribute("viewBox", "0 0 " + W + " " + H);
    svg.setAttribute("preserveAspectRatio", "none");
    svg.setAttribute("aria-hidden", "true");
    svg.innerHTML = shapes[kind]();
  });

  // The post's chart. Mauna Loa annual means (NOAA GML); the last point is illustrative.
  (function () {
    var svg = document.querySelector('svg[data-c="co2big"]');
    if (!svg) return;
    var ANN = [[1960, 316.9], [1970, 325.7], [1980, 338.8], [1990, 354.4], [2000, 369.7], [2010, 390.1], [2020, 414.2], [2024, 424.6], [2027.12, 426.5]];
    function trend(t) {
      for (var i = 1; i < ANN.length; i++) if (t <= ANN[i][0]) { var a = ANN[i - 1], b = ANN[i]; return a[1] + (b[1] - a[1]) * (t - a[0]) / (b[0] - a[0]); }
      return 426.5;
    }
    var T0 = 1960, T1 = 2027.12, PX = 498, d = "";
    function x(t) { return (t - T0) / (T1 - T0) * PX; }
    function y(v) { return 170 - (v - 290) / (440 - 290) * 170; }
    for (var t = T0; t < T1; t += .5) d += (d ? "L" : "M") + x(t).toFixed(1) + " " + y(trend(t)).toFixed(1);
    d += "L" + PX + " " + y(426.9).toFixed(1);
    svg.setAttribute("aria-hidden", "true");
    svg.innerHTML = '<path class="g" d="M0 42.5H520M0 85H520M0 127.5H520"/><path d="' + d + '"/><path class="o" d="M' + (PX - 4) + " " + (y(426.9) - 5).toFixed(1) + 'h8v10h-8z"/>';
  })();

  // ---------- motion that explains, played once each time a picture comes into view ----------
  function wait(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function onView(el, enter, leave) {
    new IntersectionObserver(function (es) { es[0].isIntersecting ? enter() : leave(); }, { threshold: .55 }).observe(el);
  }

  // Collect: the link is typed into the field, then drops in as the newest card.
  (function () {
    var fig = $("figCollect");
    if (!fig || still) return;
    var typed = fig.querySelector(".typed"), URL = "gml.noaa.gov/ccgg/trends", run = 0;
    function rest() { ++run; fig.classList.add("snap", "before", "empty"); fig.classList.remove("typing"); typed.textContent = ""; void fig.offsetWidth; fig.classList.remove("snap"); }
    async function play() {
      var id = ++run;
      await wait(500); if (id !== run) return;
      fig.classList.remove("empty"); fig.classList.add("typing");
      for (var i = 1; i <= URL.length; i++) { typed.textContent = URL.slice(0, i); await wait(34); if (id !== run) return; }
      await wait(520); if (id !== run) return;
      fig.classList.remove("typing", "before");
      fig.classList.add("empty"); typed.textContent = "";
    }
    rest();
    onView(fig, play, rest);
  })();

  // Moved: one reading ticks up, then the three cards that moved take the orange mark.
  (function () {
    var fig = $("figMoved"), val = $("val");
    if (!fig || still) return;
    var from = +val.getAttribute("data-from"), to = +val.getAttribute("data-to"), run = 0;
    function rest() { ++run; fig.classList.add("before"); val.textContent = from.toFixed(1); }
    async function play() {
      var id = ++run;
      await wait(600);
      for (var v = from + .1; v < to + .05; v += .1) {
        if (id !== run) return;
        val.classList.remove("roll"); void val.offsetWidth;
        val.textContent = v.toFixed(1); val.classList.add("roll");
        await wait(210);
      }
      if (id !== run) return;
      fig.classList.remove("before");
    }
    rest();
    onView(fig, play, rest);
  })();

  // ---------- Fast: a real filter over a small deck ----------
  (function () {
    var q = $("q"), list = $("rows"), qn = $("qn");
    if (!q) return;
    // title | host | age | yours
    var DATA = ("CO2 at Mauna Loa|gml.noaa.gov|3h|;China CO2 peak|datahub.io|14d|y;CO2 fossil by nation|datahub.io|29w|y;CO2 fossil global|datahub.io|29w|y;" +
      "Carbon price, EU ETS|ember-energy.org|2d|;World GDP growth|data.worldbank.org|7h|;UK GDP, monthly|ons.gov.uk|1w|;UK house prices|landregistry.data.gov.uk|3w|;" +
      "UK energy mix|neso.energy|1d|;UK rail punctuality|orr.gov.uk|5w|;Brent crude price|eia.gov|1d|;Natural gas prices|datahub.io|9d|y;Gold price|datahub.io|1d|y;" +
      "Wheat prices|fao.org|9d|;Battery pack prices|ourworldindata.org|6w|;Solar module prices|ourworldindata.org|1w|;Food price index|fao.org|2w|;" +
      "Global temperature anomaly|data.giss.nasa.gov|3h|;Arctic sea ice extent|nsidc.org|11h|;Sea level rise|datahub.io|4w|y;Glacier mass balance|datahub.io|7w|y;" +
      "un-population|github.com|9h|y;country-codes|github.com|3h|y;airport-codes|github.com|2mo|y;language-codes|github.com|5mo|y;S&P 500 companies|datahub.io|7w|y;" +
      "US inflation, CPI|bls.gov|5d|;US jobless claims|fred.stlouisfed.org|2d|;US yield curve|fred.stlouisfed.org|1d|;Euro area inflation|ec.europa.eu|6d|;" +
      "EV sales by market|iea.org|2d|;Electricity mix, Europe|ember-energy.org|4d|;Life expectancy|ourworldindata.org|3mo|;Child mortality|who.int|2mo|;" +
      "Measles cases|who.int|16d|;Birth rates|datahub.io|20d|y;Palmer penguins|allisonhorst.github.io|7d|;Gapminder data|gapminder.org|15d|;" +
      "Heat and cold deaths|datahub.io|13d|y;Coral bleaching events|noaa.gov|5w|;Container freight rates|drewry.co.uk|1w|;Internet users|itu.int|3mo|")
      .split(";").map(function (r) { var c = r.split("|"); return { t: c[0], h: c[1], a: c[2], y: !!c[3], key: (c[0] + " " + c[1] + (c[3] ? " yours" : " tracked")).toLowerCase() }; });
    $("qt").textContent = DATA.length;
    function esc(s) { return s.replace(/&/g, "&amp;").replace(/</g, "&lt;"); }
    function hl(s, words) {
      var low = s.toLowerCase(), i = -1, w = "";
      words.forEach(function (x) { var j = low.indexOf(x); if (j >= 0 && (i < 0 || j < i)) { i = j; w = x; } });
      return i < 0 ? esc(s) : esc(s.slice(0, i)) + "<mark>" + esc(s.slice(i, i + w.length)) + "</mark>" + esc(s.slice(i + w.length));
    }
    function render() {
      var words = q.value.toLowerCase().split(/\s+/).filter(Boolean);
      var hits = DATA.filter(function (d) { return words.every(function (w) { return d.key.indexOf(w) >= 0; }); });
      qn.textContent = hits.length;
      list.innerHTML = hits.length ? hits.slice(0, 6).map(function (d) {
        return '<li><span class="t">' + hl(d.t, words) + '</span><span class="h">' + hl(d.y ? "yours · " + d.h : d.h, words) + '</span><span class="a">' + d.a + "</span></li>";
      }).join("") : '<li class="none">No matches.</li>';
    }
    q.addEventListener("input", render);
    render();
  })();
})();
