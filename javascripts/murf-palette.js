/* Wallpaper picker: choose a palette on the home page and the whole
   docs site follows. The choice is remembered between visits. */
(function () {
  var KEY = "murf-palette";
  var NAMES = ["amber", "tide", "dusk", "nebula"];
  var root = document.documentElement;

  function read() {
    try { return window.localStorage.getItem(KEY); } catch (e) { return null; }
  }
  function write(value) {
    try { window.localStorage.setItem(KEY, value); } catch (e) { /* storage unavailable */ }
  }

  function sync() {
    var current = root.getAttribute("data-murf-palette") || "amber";
    document.querySelectorAll(".murf-swatch").forEach(function (button) {
      button.setAttribute("aria-pressed", String(button.dataset.palette === current));
    });
  }

  function apply(name) {
    if (NAMES.indexOf(name) === -1) { name = "amber"; }
    root.setAttribute("data-murf-palette", name);
    sync();
  }

  apply(read());

  document.addEventListener("click", function (event) {
    var button = event.target.closest && event.target.closest(".murf-swatch");
    if (!button) { return; }
    apply(button.dataset.palette);
    write(button.dataset.palette);
  });

  // Re-sync after instant navigation swaps the page content.
  if (window.document$) {
    window.document$.subscribe(sync);
  } else {
    document.addEventListener("DOMContentLoaded", sync);
  }
})();