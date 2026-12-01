// Download page: point the big button at the visitor's own platform.
(function () {
  var base = "https://github.com/datasets/datadeck/releases/latest/download/";
  var ua = navigator.userAgent || "";
  var pick = null;
  if (/Windows/i.test(ua)) pick = ["Download for Windows", "DataDeck-windows-x86_64.zip", "Preview · Windows 10 or 11, 64-bit · .zip"];
  else if (/Linux/i.test(ua) && !/Android/i.test(ua)) pick = ["Download for Linux", "DataDeck-linux-x86_64.tar.gz", "Preview · x86_64 · .tar.gz"];
  function apply() {
    var btn = document.getElementById("dl-primary");
    var note = document.getElementById("dl-primary-note");
    if (!btn || !pick) return;
    btn.textContent = pick[0];
    btn.href = base + pick[1];
    if (note) note.textContent = pick[2];
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", apply);
  else apply();
})();
