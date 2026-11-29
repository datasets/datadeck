// Swap the navbar's logo <img> for an inline SVG so the hand of cards can fan
// open on load and flick shut-and-open on hover. Styles are in custom.css (.dd-fan).
(function () {
  var SVG = '<svg class="dd-fan site-navbar-site-logo" viewBox="0 0 64 64" aria-hidden="true">' +
    '<g class="c1"><rect x="20" y="10" width="24" height="36" rx="3"/></g>' +
    '<g class="c2"><rect x="20" y="10" width="24" height="36" rx="3"/></g>' +
    '<g class="c3"><rect x="20" y="10" width="24" height="36" rx="3"/><rect class="pip" x="23.9" y="13.9" width="3.3" height="8.25" rx="0.9"/></g>' +
    '</svg>';
  function swap() {
    var img = document.querySelector("img.site-navbar-site-logo");
    if (!img) return;
    var wrap = document.createElement("span");
    wrap.innerHTML = SVG;
    img.replaceWith(wrap.firstChild);
  }
  function start() {
    swap();
    new MutationObserver(swap).observe(document.body, { childList: true, subtree: true });
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})();
