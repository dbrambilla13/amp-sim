// One language at a time: the saved choice, else the browser's, else English. Shared by every page.
(() => {
  const root = document.documentElement;
  const saved = localStorage.getItem("lang");
  setLang(saved || ((navigator.language || "").toLowerCase().startsWith("it") ? "it" : "en"));
  document.querySelectorAll("[data-set-lang]").forEach((b) =>
    b.addEventListener("click", () => { setLang(b.dataset.setLang); localStorage.setItem("lang", b.dataset.setLang); }));

  function setLang(lang) {
    root.dataset.lang = lang;
    root.lang = lang;
    document.querySelectorAll("[data-set-lang]").forEach((b) =>
      b.setAttribute("aria-pressed", String(b.dataset.setLang === lang)));
  }
})();
