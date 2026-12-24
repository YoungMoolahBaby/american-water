(function () {
  "use strict";

  const views = ["scorecard", "tap", "fixes", "governance"];
  const navTabs = Array.from(document.querySelectorAll("[data-nav]"));
  const panels = Array.from(document.querySelectorAll("[data-view]"));

  function showView(name, pushHash) {
    const target = views.includes(name) ? name : "scorecard";
    navTabs.forEach((btn) => {
      const on = btn.dataset.nav === target;
      btn.classList.toggle("active", on);
      btn.setAttribute("aria-selected", on ? "true" : "false");
    });
    panels.forEach((p) => {
      p.hidden = p.dataset.view !== target;
    });
    if (pushHash) {
      history.replaceState(null, "", "#" + target);
    }
  }

  function selectCity(cityId, focusStd) {
    const tabs = Array.from(document.querySelectorAll("[data-city-tab]"));
    const dossiers = Array.from(document.querySelectorAll("[data-city-panel]"));
    const colBtns = Array.from(document.querySelectorAll(".hm-col-btn"));
    if (!dossiers.some((d) => d.dataset.cityPanel === cityId)) return;

    tabs.forEach((t) => {
      const on = t.dataset.cityTab === cityId;
      t.classList.toggle("active", on);
      t.setAttribute("aria-selected", on ? "true" : "false");
    });
    colBtns.forEach((b) => b.classList.toggle("active", b.dataset.selectCity === cityId));
    dossiers.forEach((d) => {
      d.hidden = d.dataset.cityPanel !== cityId;
    });

    if (focusStd) {
      const key = cityId + "__" + focusStd;
      const row = document.querySelector('[data-tap-row="' + key + '"]');
      const detail = document.querySelector('[data-tap-detail="' + key + '"]');
      if (row && detail) {
        row.classList.add("open");
        row.setAttribute("aria-expanded", "true");
        detail.hidden = false;
        row.classList.remove("flash");
        void row.offsetWidth;
        row.classList.add("flash");
        row.scrollIntoView({ behavior: "smooth", block: "center" });
      }
    }
  }

  function routeFromHash() {
    const raw = (location.hash || "#scorecard").replace(/^#/, "");
    const parts = raw.split("/");
    const view = parts[0] || "scorecard";
    const sub = parts[1] || "";
    showView(view, false);
    if (view === "tap" && sub) {
      selectCity(sub, parts[2] || "");
    } else if (view === "fixes" && sub) {
      const el = document.getElementById("fix-" + sub);
      if (el) {
        el.classList.remove("flash");
        void el.offsetWidth;
        el.classList.add("flash");
        el.scrollIntoView({ behavior: "smooth", block: "center" });
      }
    }
  }

  navTabs.forEach((btn) => {
    btn.addEventListener("click", () => {
      showView(btn.dataset.nav, true);
      window.scrollTo({ top: 0, behavior: "instant" });
    });
  });

  window.addEventListener("hashchange", routeFromHash);

  // Generic expandable table rows (scorecard, city tap rows, funding streams)
  document.addEventListener("click", (e) => {
    const row = e.target.closest("tr.expand-row");
    if (!row || e.target.closest("a, button")) return;
    toggleExpandRow(row);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key !== "Enter" && e.key !== " ") return;
    const row = e.target.closest("tr.expand-row");
    if (!row) return;
    e.preventDefault();
    toggleExpandRow(row);
  });

  function toggleExpandRow(row) {
    const detail = row.nextElementSibling;
    if (!detail || !detail.classList.contains("detail-row")) return;
    const open = detail.hidden;
    detail.hidden = !open;
    row.classList.toggle("open", open);
    row.setAttribute("aria-expanded", open ? "true" : "false");
  }

  // Scorecard filters
  let scStatus = "all";
  let scTheme = "all";
  const scSearch = document.getElementById("sc-search");
  const scToggleAll = document.getElementById("sc-toggle-all");
  let scExpandedAll = false;

  function applyScorecardFilters() {
    const q = (scSearch ? scSearch.value : "").trim().toLowerCase();
    const rows = Array.from(document.querySelectorAll("[data-sc-row]"));
    let visible = 0;
    rows.forEach((row) => {
      const okStatus = scStatus === "all" || row.dataset.status === scStatus;
      const okTheme = scTheme === "all" || row.dataset.theme === scTheme;
      const okQuery = !q || (row.dataset.search || "").includes(q);
      const show = okStatus && okTheme && okQuery;
      row.hidden = !show;
      const detail = row.nextElementSibling;
      if (detail && detail.classList.contains("detail-row")) {
        if (!show) {
          detail.hidden = true;
          row.classList.remove("open");
          row.setAttribute("aria-expanded", "false");
        }
      }
      if (show) visible++;
    });
    document.querySelectorAll("[data-theme-block]").forEach((block) => {
      const anyVisible = Array.from(block.querySelectorAll("[data-sc-row]")).some((r) => !r.hidden);
      block.hidden = !anyVisible;
    });
    const empty = document.getElementById("sc-empty");
    if (empty) empty.hidden = visible > 0;
  }

  document.querySelectorAll("[data-sc-status]").forEach((btn) => {
    btn.addEventListener("click", () => {
      scStatus = btn.dataset.scStatus;
      document.querySelectorAll("[data-sc-status]").forEach((b) => b.classList.toggle("active", b === btn));
      applyScorecardFilters();
    });
  });
  document.querySelectorAll("[data-sc-theme]").forEach((btn) => {
    btn.addEventListener("click", () => {
      scTheme = btn.dataset.scTheme;
      document.querySelectorAll("[data-sc-theme]").forEach((b) => b.classList.toggle("active", b === btn));
      applyScorecardFilters();
    });
  });
  if (scSearch) scSearch.addEventListener("input", applyScorecardFilters);
  if (scToggleAll) {
    scToggleAll.addEventListener("click", () => {
      scExpandedAll = !scExpandedAll;
      scToggleAll.textContent = scExpandedAll ? "Collapse all" : "Expand all";
      document.querySelectorAll("[data-sc-row]").forEach((row) => {
        if (row.hidden) return;
        const detail = row.nextElementSibling;
        if (detail && detail.classList.contains("detail-row")) {
          detail.hidden = !scExpandedAll;
          row.classList.toggle("open", scExpandedAll);
          row.setAttribute("aria-expanded", scExpandedAll ? "true" : "false");
        }
      });
    });
  }

  // Your Tap: heatmap clicks & city tab switcher
  document.querySelectorAll("[data-city-tab]").forEach((btn) => {
    btn.addEventListener("click", () => {
      selectCity(btn.dataset.cityTab, "");
      history.replaceState(null, "", "#tap/" + btn.dataset.cityTab);
    });
  });
  document.querySelectorAll("[data-select-city]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const cid = btn.dataset.selectCity;
      const std = btn.dataset.focusStd || "";
      selectCity(cid, std);
      history.replaceState(null, "", "#tap/" + cid + (std ? "/" + std : ""));
      if (!std) {
        const panel = document.querySelector('[data-city-panel="' + cid + '"]');
        if (panel) panel.scrollIntoView({ behavior: "smooth", block: "start" });
      }
    });
  });

  // Cross-view jump chips (city -> fix, project -> city, seam -> city)
  document.querySelectorAll("[data-jump-fix]").forEach((a) => {
    a.addEventListener("click", (e) => {
      e.preventDefault();
      const fid = a.dataset.jumpFix;
      fxScale = "all";
      if (fxHazard) fxHazard.value = "all";
      document.querySelectorAll("[data-fx-scale]").forEach((b) => b.classList.toggle("active", b.dataset.fxScale === "all"));
      applyFixFilters();
      showView("fixes", false);
      history.replaceState(null, "", "#fixes/" + fid);
      const el = document.getElementById("fix-" + fid);
      if (el) {
        el.classList.remove("flash");
        void el.offsetWidth;
        el.classList.add("flash");
        el.scrollIntoView({ behavior: "smooth", block: "center" });
      }
    });
  });
  document.querySelectorAll("[data-jump-city]").forEach((a) => {
    a.addEventListener("click", (e) => {
      e.preventDefault();
      const cid = a.dataset.jumpCity;
      showView("tap", false);
      selectCity(cid, "");
      history.replaceState(null, "", "#tap/" + cid);
      const panel = document.querySelector('[data-city-panel="' + cid + '"]');
      if (panel) panel.scrollIntoView({ behavior: "smooth", block: "start" });
    });
  });

  // Fixes filters
  let fxScale = "all";
  const fxHazard = document.getElementById("fx-hazard");

  function applyFixFilters() {
    const hz = fxHazard ? fxHazard.value : "all";
    const cards = Array.from(document.querySelectorAll("#fx-grid .fix-card"));
    let visible = 0;
    cards.forEach((card) => {
      const okScale = fxScale === "all" || card.dataset.scale === fxScale;
      const hazards = (card.dataset.hazards || "").split(",");
      const okHaz = hz === "all" || hazards.includes(hz);
      card.hidden = !(okScale && okHaz);
      card.querySelectorAll("[data-htag]").forEach((tag) => {
        tag.classList.toggle("match", hz !== "all" && tag.dataset.htag === hz);
      });
      if (!card.hidden) visible++;
    });
    const empty = document.getElementById("fx-empty");
    if (empty) empty.hidden = visible > 0;
  }

  document.querySelectorAll("[data-fx-scale]").forEach((btn) => {
    btn.addEventListener("click", () => {
      fxScale = btn.dataset.fxScale;
      document.querySelectorAll("[data-fx-scale]").forEach((b) => b.classList.toggle("active", b === btn));
      applyFixFilters();
    });
  });
  if (fxHazard) fxHazard.addEventListener("change", applyFixFilters);

  // Governance filters
  document.querySelectorAll("[data-gov-jur]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const jur = btn.dataset.govJur;
      document.querySelectorAll("[data-gov-jur]").forEach((b) => b.classList.toggle("active", b === btn));
      document.querySelectorAll("[data-gov-body-row]").forEach((row) => {
        row.hidden = jur !== "all" && row.dataset.jur !== jur;
      });
    });
  });
  document.querySelectorAll("[data-fs-scope]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const scope = btn.dataset.fsScope;
      document.querySelectorAll("[data-fs-scope]").forEach((b) => b.classList.toggle("active", b === btn));
      document.querySelectorAll("[data-fs-row]").forEach((row) => {
        const show = scope === "all" || row.dataset.scope === scope;
        row.hidden = !show;
        const detail = row.nextElementSibling;
        if (detail && detail.classList.contains("detail-row") && !show) {
          detail.hidden = true;
          row.classList.remove("open");
          row.setAttribute("aria-expanded", "false");
        }
      });
    });
  });

  routeFromHash();
})();
