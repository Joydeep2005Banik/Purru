(function () {
  "use strict";

  const THEME_KEY = "purru-theme";
  const VISIT_KEY = "purru_visit_counted";
  const VISIT_CACHE_KEY = "purru_visit_count";
  const GITHUB_RELEASES_URL = "https://api.github.com/repos/Joydeep2005Banik/Purru/releases";
  const GITHUB_MAIN_COMMIT_URL = "https://api.github.com/repos/Joydeep2005Banik/Purru/commits/main";
  const ABACUS_NAMESPACE = "purru-desktop.vercel.app";
  const ABACUS_KEY = "visits";
  const ABACUS_HIT_URL = "https://abacus.jasoncameron.dev/hit/" + ABACUS_NAMESPACE + "/" + ABACUS_KEY;
  const ABACUS_GET_URL = "https://abacus.jasoncameron.dev/get/" + ABACUS_NAMESPACE + "/" + ABACUS_KEY;

  const metaScheme = document.querySelector('meta[name="color-scheme"]');
  const themeBtn = document.getElementById("theme-toggle");

  function getStoredTheme() {
    try {
      const saved = localStorage.getItem(THEME_KEY);
      return saved === "dark" || saved === "light" ? saved : "light";
    } catch {
      return "light";
    }
  }

  function applyTheme(theme) {
    const resolved = theme === "dark" ? "dark" : "light";
    document.documentElement.setAttribute("data-theme", resolved);
    if (metaScheme) {
      metaScheme.setAttribute("content", resolved);
    }
    if (themeBtn) {
      const isDark = resolved === "dark";
      themeBtn.setAttribute("aria-pressed", String(isDark));
      themeBtn.setAttribute(
        "aria-label",
        isDark ? "Switch to light mode" : "Switch to dark mode"
      );
    }
  }

  applyTheme(getStoredTheme());

  if (themeBtn) {
    themeBtn.addEventListener("click", () => {
      const current = document.documentElement.getAttribute("data-theme");
      const next = current === "dark" ? "light" : "dark";
      applyTheme(next);
      try {
        localStorage.setItem(THEME_KEY, next);
      } catch {
        // Ignore storage write errors in restricted browsing modes.
      }
    });
  }

  window.addEventListener("storage", (event) => {
    if (event.key === THEME_KEY) {
      applyTheme(event.newValue || "light");
    }
  });

  // Hero cat click speech-bubble reaction
  const catTrigger = document.getElementById("cat-trigger");
  const catBubble = document.getElementById("cat-bubble");
  if (catTrigger && catBubble) {
    const reactions = [
      "prrr...",
      "*stretch*",
      "mrrrow?",
      "*tail wag*",
      "*purr purr*",
      "zZz..."
    ];
    let reactionIdx = 0;
    let hideTimer = null;

    catTrigger.addEventListener("click", () => {
      catBubble.textContent = reactions[reactionIdx % reactions.length];
      reactionIdx += 1;
      catBubble.classList.add("is-visible");
      if (hideTimer) {
        clearTimeout(hideTimer);
      }
      hideTimer = setTimeout(() => {
        catBubble.classList.remove("is-visible");
      }, 2600);
    });
  }

  // Accessible Behavior Preview Tabs
  const tabs = Array.from(document.querySelectorAll('[role="tab"]'));
  const previewImg = document.getElementById("behavior-preview");
  const previewCaption = document.getElementById("behavior-caption");
  const behaviorPanel = document.getElementById("behavior-panel");

  function selectTab(tab, moveFocus) {
    if (!tab || !previewImg || !previewCaption) return;
    for (const item of tabs) {
      const active = item === tab;
      item.setAttribute("aria-selected", String(active));
      item.setAttribute("tabindex", active ? "0" : "-1");
    }
    if (behaviorPanel && tab.id) {
      behaviorPanel.setAttribute("aria-labelledby", tab.id);
    }
    const nextSrc = tab.dataset.src;
    const nextAlt = tab.dataset.alt;
    const nextCaption = tab.dataset.caption;
    if (nextSrc) previewImg.setAttribute("src", nextSrc);
    if (nextAlt) previewImg.setAttribute("alt", nextAlt);
    if (nextCaption) previewCaption.textContent = nextCaption;

    if (moveFocus) {
      tab.focus();
    }
  }

  if (tabs.length > 0) {
    tabs.forEach((tab, idx) => {
      tab.addEventListener("click", () => selectTab(tab, false));
      tab.addEventListener("keydown", (event) => {
        let nextIdx = null;
        if (event.key === "ArrowRight") {
          nextIdx = (idx + 1) % tabs.length;
        } else if (event.key === "ArrowLeft") {
          nextIdx = (idx - 1 + tabs.length) % tabs.length;
        } else if (event.key === "Home") {
          nextIdx = 0;
        } else if (event.key === "End") {
          nextIdx = tabs.length - 1;
        }
        if (nextIdx !== null) {
          event.preventDefault();
          selectTab(tabs[nextIdx], true);
        }
      });
    });
  }

  // Copy terminal command button
  const copyBtn = document.getElementById("copy-install-btn");
  const installCmd = document.getElementById("install-cmd");
  const copyStatus = document.getElementById("copy-status");

  async function copyText(text) {
    if (navigator.clipboard && window.isSecureContext) {
      await navigator.clipboard.writeText(text);
      return;
    }
    const helper = document.createElement("textarea");
    helper.value = text;
    helper.setAttribute("readonly", "");
    helper.style.position = "fixed";
    helper.style.opacity = "0";
    document.body.appendChild(helper);
    helper.select();
    const ok = document.execCommand("copy");
    document.body.removeChild(helper);
    if (!ok) {
      throw new Error("Copy failed");
    }
  }

  if (copyBtn && installCmd) {
    let resetTimer = null;
    copyBtn.addEventListener("click", async () => {
      const cmdText = (installCmd.textContent || "").trim();
      if (!cmdText) return;
      try {
        await copyText(cmdText);
        copyBtn.textContent = "Copied!";
        if (copyStatus) {
          copyStatus.textContent = "Install command copied to clipboard.";
        }
      } catch {
        copyBtn.textContent = "Copy failed";
        if (copyStatus) {
          copyStatus.textContent = "Could not copy automatically; please select and copy the command.";
        }
      }
      if (resetTimer) {
        clearTimeout(resetTimer);
      }
      resetTimer = setTimeout(() => {
        copyBtn.textContent = "Copy";
      }, 2000);
    });
  }

  // Live Stats Hydration (index page only)
  const statVisitors = document.getElementById("stat-visitors");
  const statVisitorsNote = document.getElementById("stat-visitors-note");
  const statDownloads = document.getElementById("stat-downloads");
  const statDownloadsNote = document.getElementById("stat-downloads-note");
  const statUpdated = document.getElementById("stat-updated");
  const statUpdatedNote = document.getElementById("stat-updated-note");
  const heroVersion = document.getElementById("hero-version");

  const numFmt = new Intl.NumberFormat();
  const dateFmt = new Intl.DateTimeFormat(undefined, {
    month: "short",
    day: "numeric",
    year: "numeric"
  });

  async function loadVisitorStats() {
    if (!statVisitors || !statVisitorsNote) return;

    let alreadyCounted = false;
    let cachedCount = null;
    try {
      alreadyCounted = sessionStorage.getItem(VISIT_KEY) === "1";
      cachedCount = sessionStorage.getItem(VISIT_CACHE_KEY);
    } catch {
      alreadyCounted = false;
    }

    if (alreadyCounted && cachedCount !== null && /^\d+$/.test(cachedCount)) {
      statVisitors.textContent = Number(cachedCount).toLocaleString();
      statVisitorsNote.textContent = "Unique sessions tracked";
    }

    const endpoint = alreadyCounted ? ABACUS_GET_URL : ABACUS_HIT_URL;
    try {
      const res = await fetch(endpoint, { method: "GET" });
      if (!res.ok) throw new Error("Counter request failed");
      const data = await res.json();
      const count = Number(data && data.value);
      if (!Number.isFinite(count)) throw new Error("Invalid counter payload");

      statVisitors.textContent = count.toLocaleString();
      statVisitorsNote.textContent = "Unique sessions tracked";
      try {
        sessionStorage.setItem(VISIT_KEY, "1");
        sessionStorage.setItem(VISIT_CACHE_KEY, String(count));
      } catch {
        // Ignore storage errors.
      }
    } catch {
      if (statVisitors.textContent === "—") {
        statVisitorsNote.textContent = "Unavailable (blocked or offline)";
      }
    }
  }

  async function loadGitHubStats() {
    if (!statDownloads || !statUpdated) return;
    try {
      const res = await fetch(GITHUB_RELEASES_URL, {
        headers: { Accept: "application/vnd.github+json" }
      });
      if (!res.ok) throw new Error("GitHub API error");
      const releases = await res.json();
      if (!Array.isArray(releases) || releases.length === 0) {
        throw new Error("No releases returned");
      }

      let totalDownloads = 0;
      for (const rel of releases) {
        if (Array.isArray(rel.assets)) {
          for (const asset of rel.assets) {
            totalDownloads += Number(asset.download_count || 0);
          }
        }
      }

      statDownloads.textContent = numFmt.format(totalDownloads);
      if (statDownloadsNote) {
        statDownloadsNote.textContent =
          releases.length === 1
            ? "Across 1 published release"
            : "Across " + releases.length + " releases";
      }

      const latest = releases.find((r) => !r.draft && !r.prerelease) || releases[0];
      if (latest) {
        const tag = latest.tag_name || "v0.1.0";
        statUpdated.textContent = tag;
        if (heroVersion) heroVersion.textContent = tag;
        if (statUpdatedNote && latest.published_at) {
          const dt = new Date(latest.published_at);
          if (!Number.isNaN(dt.getTime())) {
            statUpdatedNote.textContent = "Released " + dateFmt.format(dt);
          }
        }
      }
    } catch {
      if (statDownloadsNote) {
        statDownloadsNote.textContent = "See GitHub Releases (API unavailable)";
      }
      try {
        const commitRes = await fetch(GITHUB_MAIN_COMMIT_URL, {
          headers: { Accept: "application/vnd.github+json" }
        });
        if (commitRes.ok) {
          const commitData = await commitRes.json();
          const commitDate = commitData?.commit?.committer?.date;
          if (commitDate && statUpdatedNote) {
            const dt = new Date(commitDate);
            if (!Number.isNaN(dt.getTime())) {
              statUpdatedNote.textContent = "Updated " + dateFmt.format(dt);
            }
          }
        }
      } catch {
        if (statUpdatedNote) {
          statUpdatedNote.textContent = "Dec 13, 2026";
        }
      }
    }
  }

  if (statVisitors || statDownloads) {
    loadVisitorStats();
    loadGitHubStats();
  }
})();

