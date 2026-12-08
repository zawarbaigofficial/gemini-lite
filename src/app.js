(() => {
  "use strict";

  /* Where the app goes once the device has internet. */
  const GEMINI_URL = "https://gemini.google.com/app";

  /* Tiny endpoints that answer fast and always exist on Google's edge. */
  const PROBE_URLS = [
    "https://www.gstatic.com/generate_204",
    "https://connectivitycheck.gstatic.com/generate_204",
  ];

  const MIN_LOADING_MS = 1200; // keeps the loading screen readable, not a flicker
  const PROBE_TIMEOUT_MS = 5000;

  const loadingState = document.getElementById("state-loading");
  const offlineState = document.getElementById("state-offline");
  const statusText = document.getElementById("status-text");
  const retryButton = document.getElementById("retry-button");

  let checking = false;
  let launched = false;

  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

  function show(state) {
    loadingState.hidden = state !== "loading";
    offlineState.hidden = state !== "offline";
    loadingState.setAttribute("aria-busy", state === "loading" ? "true" : "false");
  }

  /* A no-cors request resolves even for opaque responses, so it only tells us
     whether the network could reach the host at all. */
  async function probe(url) {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), PROBE_TIMEOUT_MS);
    try {
      await fetch(`${url}?_=${Date.now()}`, {
        method: "GET",
        mode: "no-cors",
        cache: "no-store",
        redirect: "follow",
        credentials: "omit",
        signal: controller.signal,
      });
      return true;
    } catch (error) {
      return false;
    } finally {
      clearTimeout(timer);
    }
  }

  async function hasInternet() {
    for (const url of PROBE_URLS) {
      if (await probe(url)) return true;
    }
    return false;
  }

  function openGemini() {
    launched = true;
    statusText.textContent = "Opening Gemini";
    document.body.classList.add("is-leaving");
    window.setTimeout(() => {
      window.location.replace(GEMINI_URL);
    }, 320);
  }

  async function check() {
    if (checking || launched) return;
    checking = true;
    retryButton.classList.add("is-busy");
    show("loading");

    const startedAt = Date.now();
    const online = await hasInternet();
    const remaining = MIN_LOADING_MS - (Date.now() - startedAt);
    if (remaining > 0) await sleep(remaining);

    checking = false;
    retryButton.classList.remove("is-busy");

    if (online) {
      openGemini();
    } else {
      show("offline");
    }
  }

  retryButton.addEventListener("click", check);

  window.addEventListener("offline", () => {
    if (launched || checking) return;
    show("offline");
  });

  window.addEventListener("online", () => {
    if (launched || checking) return;
    if (!offlineState.hidden) check();
  });

  check();
})();
