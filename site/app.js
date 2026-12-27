(function () {
  "use strict";

  function csvCell(v) {
    if (v === null || v === undefined) return "";
    const s = String(v);
    if (/[",\r\n]/.test(s)) return '"' + s.replace(/"/g, '""') + '"';
    return s;
  }

  function downloadCsv(filename, headers, rows) {
    const lines = [headers.map(csvCell).join(",")];
    for (let i = 0; i < rows.length; i++) {
      lines.push(rows[i].map(csvCell).join(","));
    }
    const blob = new Blob(["\uFEFF" + lines.join("\r\n") + "\r\n"], {
      type: "text/csv;charset=utf-8;",
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  function slugifyName(s) {
    return String(s || "export")
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-+|-+$/g, "") || "export";
  }

  function buildShareUrl(hash) {
    const cleanHash = String(hash || "").replace(/^#*/, "");
    return location.href.split("#")[0] + (cleanHash ? "#" + cleanHash : "");
  }

  function copyTextWithFeedback(btn, text) {
    const flash = () => {
      if (!btn) return;
      const orig = btn.dataset.origLabel || btn.textContent;
      btn.dataset.origLabel = orig;
      btn.textContent = "Copied!";
      clearTimeout(btn._copyTimer);
      btn._copyTimer = setTimeout(() => { btn.textContent = orig; }, 1800);
    };
    if (navigator.clipboard && typeof navigator.clipboard.writeText === "function") {
      navigator.clipboard.writeText(text).then(flash).catch(() => {
        const ta = document.createElement("textarea");
        ta.value = text;
        ta.style.position = "fixed";
        ta.style.opacity = "0";
        document.body.appendChild(ta);
        ta.select();
        try { document.execCommand("copy"); } catch (_) {}
        document.body.removeChild(ta);
        flash();
      });
    } else {
      const ta = document.createElement("textarea");
      ta.value = text;
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      try { document.execCommand("copy"); } catch (_) {}
      document.body.removeChild(ta);
      flash();
    }
  }

  document.querySelectorAll("[data-print-brief]").forEach((btn) => {
    btn.addEventListener("click", () => window.print());
  });
  document.querySelectorAll("[data-copy-target]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const el = document.getElementById(btn.dataset.copyTarget);
      if (el) copyTextWithFeedback(btn, el.textContent || "");
    });
  });
  document.querySelectorAll("[data-copy-link]").forEach((btn) => {
    btn.addEventListener("click", () => {
      copyTextWithFeedback(btn, buildShareUrl(btn.dataset.copyLink));
    });
  });

  // Clean "+ More filters" expandable toggle across Hub & County toolbars
  document.querySelectorAll("[data-toggle-more]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const target = document.getElementById(btn.dataset.toggleMore);
      if (!target) return;
      target.hidden = !target.hidden;
      btn.textContent = target.hidden ? "+ More filters" : "− Fewer filters";
      btn.classList.toggle("active", !target.hidden);
    });
  });

  // National Hub 4-Tab Switcher (Overview & Map | Compare States & Funding | All Counties | Cities & Briefings)
  function showHubTab(target) {
    const hubTabs = document.querySelectorAll("[data-hub-tab]");
    const hubPanels = document.querySelectorAll("[data-hub-panel]");
    if (!hubTabs.length || !hubPanels.length) return;
    hubTabs.forEach((b) => {
      const on = b.dataset.hubTab === target;
      b.classList.toggle("active", on);
      b.setAttribute("aria-selected", on ? "true" : "false");
    });
    hubPanels.forEach((p) => {
      p.hidden = p.dataset.hubPanel !== target;
    });
  }
  document.querySelectorAll("[data-hub-tab]").forEach((btn) => {
    btn.addEventListener("click", () => showHubTab(btn.dataset.hubTab));
  });
  document.querySelectorAll("[data-jump-hub]").forEach((link) => {
    link.addEventListener("click", (e) => {
      e.preventDefault();
      showHubTab(link.dataset.jumpHub);
      const nav = document.getElementById("hub-nav-bar");
      if (nav) nav.scrollIntoView({ behavior: "smooth", block: "start" });
    });
  });
  function syncHubTabFromHash() {
    const raw = (location.hash || "").replace(/^#/, "");
    if (raw.startsWith("compare-states=") || raw.startsWith("alloc=") || raw === "national-funding-tool" || raw === "national-l4-rollup") {
      showHubTab("funding");
    } else if (raw.startsWith("compare-counties=") || raw === "national-county-search") {
      showHubTab("counties");
    } else if (raw === "national-cities" || raw === "national-outreach-card") {
      showHubTab("cities");
    }
  }
  syncHubTabFromHash();
  window.addEventListener("hashchange", syncHubTabFromHash);

  const stepTabs = Array.from(document.querySelectorAll("[data-step-tab]"));
  const stepGroups = Array.from(document.querySelectorAll("[data-step-group]"));
  const navTabs = Array.from(document.querySelectorAll("[data-nav]"));
  const panels = Array.from(document.querySelectorAll("[data-view]"));
  const views = panels.map((p) => p.dataset.view);
  const VIEW_TO_STEP = {
    scorecard: "water",
    tap: "water",
    counties: "water",
    fixes: "fixes",
    governance: "fixes",
    sandbox: "plan",
    blueprint: "plan",
  };
  const stepLastView = {};

  function openAncestorDetails(el) {
    let cur = el ? el.parentElement : null;
    while (cur) {
      if (cur.tagName === "DETAILS") cur.open = true;
      cur = cur.parentElement;
    }
  }

  function showView(name, pushHash) {
    const target = views.includes(name) ? name : "scorecard";
    const step = VIEW_TO_STEP[target] || "water";
    stepLastView[step] = target;
    stepTabs.forEach((btn) => {
      const on = btn.dataset.stepTab === step;
      btn.classList.toggle("active", on);
      btn.setAttribute("aria-selected", on ? "true" : "false");
    });
    stepGroups.forEach((grp) => {
      grp.hidden = grp.dataset.stepGroup !== step;
    });
    navTabs.forEach((btn) => {
      const on = btn.dataset.nav === target;
      btn.classList.toggle("active", on);
      btn.setAttribute("aria-selected", on ? "true" : "false");
    });
    panels.forEach((p) => {
      p.hidden = p.dataset.view !== target;
    });
    if (target === "counties" && typeof window.__awSelectCounty === "function") {
      window.__awSelectCounty("");
    }
    if (pushHash) {
      history.replaceState(null, "", "#" + target);
    }
  }

  stepTabs.forEach((btn) => {
    btn.addEventListener("click", () => {
      const step = btn.dataset.stepTab;
      const fallback = btn.dataset.stepDefault || "scorecard";
      const target = stepLastView[step] || fallback;
      showView(target, true);
      window.scrollTo({ top: 0, behavior: "instant" });
    });
  });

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
        openAncestorDetails(row);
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
        openAncestorDetails(el);
        el.classList.remove("flash");
        void el.offsetWidth;
        el.classList.add("flash");
        el.scrollIntoView({ behavior: "smooth", block: "center" });
      }
    } else if (view === "sandbox" && sub && typeof selectSandboxModel === "function") {
      selectSandboxModel(sub, false);
    } else if (view === "counties" && typeof window.__awSelectCounty === "function") {
      window.__awSelectCounty(sub);
    }
  }

  navTabs.forEach((btn) => {
    btn.addEventListener("click", () => {
      showView(btn.dataset.nav, true);
      window.scrollTo({ top: 0, behavior: "instant" });
    });
  });

  // Cross-view jump buttons (State Hero & Blueprint -> Counties, Blueprint, Sandbox, Fixes)
  document.querySelectorAll("[data-nav-jump]").forEach((btn) => {
    btn.addEventListener("click", (e) => {
      e.preventDefault();
      const target = btn.dataset.navJump;
      showView(target, true);
      if (target === "counties" && typeof window.__awSelectCounty === "function") {
        window.__awSelectCounty("");
      }
      window.scrollTo({ top: 0, behavior: "instant" });
    });
  });

  // State Hero instant ZIP / county / utility lookup -> jumps into #view-counties pre-filtered
  const stHeroForm = document.getElementById("st-hero-search-form");
  const stHeroInput = document.getElementById("st-hero-search");
  if (stHeroForm && stHeroInput) {
    stHeroForm.addEventListener("submit", (e) => {
      e.preventDefault();
      const q = stHeroInput.value.trim();
      showView("counties", true);
      if (typeof window.__awSearchCounties === "function") {
        window.__awSearchCounties(q);
      } else if (typeof window.__awSelectCounty === "function") {
        window.__awSelectCounty("");
      }
      window.scrollTo({ top: 0, behavior: "instant" });
    });
  }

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

  // =========================================================================
  // Live Rust -> WebAssembly Sandbox (`site/explorer.wasm`)
  // =========================================================================
  const SB_SPECS = {
    st_paul: {
      title: "St. Paul (SPRWS) to Global Best-in-Class",
      desc: "Optimize lead-line dig-out pace, McCarrons post-filter GAC polishing (under locked US EPA SWTR chloramine law), DMA leak sensors, LSLR grant share, and Phase-1 regional headroom sharing.",
      controls: [
        { id: "lsl_rate", label: "Lead line pace (lines/yr)", min: 1200, max: 4000, step: 50, val: 2200, fmt: (v) => v + "/yr" },
        { id: "pou", label: "Interim NSF-53 filters (% LSL homes)", min: 0, max: 100, step: 5, val: 95, fmt: (v) => v + "%" },
        { id: "ebct", label: "McCarrons post-filter GAC EBCT (min)", min: 0, max: 20, step: 0.5, val: 15.0, fmt: (v) => (v < 0.1 ? "none" : v.toFixed(1) + " min") },
        { id: "regen", label: "GAC reactivation interval (yr)", min: 0.5, max: 3.0, step: 0.05, val: 0.95, fmt: (v) => v.toFixed(2) + " yr" },
        { id: "dma", label: "DMA + acoustic leak sensors (% grid)", min: 0, max: 100, step: 5, val: 100, fmt: (v) => v + "%" },
        { id: "renewal", label: "Cast-iron main renewal (mi/yr)", min: 4, max: 24, step: 0.5, val: 14.0, fmt: (v) => v.toFixed(1) + " mi/yr" },
        { id: "grant", label: "State/Federal LSLR grant share (%)", min: 0, max: 100, step: 5, val: 50, fmt: (v) => v + "%" },
        { id: "export", label: "Phase-1 regional headroom sold (MGD)", min: 0, max: 30, step: 1, val: 15, fmt: (v) => v + " MGD" },
      ],
      presets: [
        { label: "Certified + 15 MGD Sharing", vals: { lsl_rate: 2200, pou: 95, ebct: 15.0, regen: 0.95, dma: 100, renewal: 14.0, grant: 50, export: 15 } },
        { label: "Certified Standalone", vals: { lsl_rate: 2200, pou: 95, ebct: 15.0, regen: 0.95, dma: 100, renewal: 14.0, grant: 50, export: 0 } },
        { label: "0% LSLR Grants", vals: { lsl_rate: 2200, pou: 95, ebct: 15.0, regen: 0.95, dma: 100, renewal: 14.0, grant: 0, export: 0 } },
        { label: "No DMA (Dig 24 mi/yr — Fail)", vals: { lsl_rate: 2300, pou: 100, ebct: 14.0, regen: 0.90, dma: 0, renewal: 24.0, grant: 50, export: 0 } },
        { label: "Status Quo 2025 (Fail)", vals: { lsl_rate: 1400, pou: 0, ebct: 0, regen: 4.0, dma: 0, renewal: 8.0, grant: 50, export: 0 } },
      ],
      evalWasm: (w, v) => w.eval_st_paul(v.lsl_rate, v.pou, v.ebct, v.regen, v.dma, v.renewal, v.grant, v.export),
    },
    interconnect: {
      title: "South St. Paul <-> SPRWS Wholesale Interconnect",
      desc: "Explore why SPRWS retail pricing ($6.72/kgal) kills a physically optimal AWWA C151 interconnect, and watch undersized pipes fail unseen Year-20 fire-flow & sag holdouts.",
      controls: [
        { id: "rate", label: "SPRWS wholesale tariff ($/1,000 gal)", min: 0.50, max: 7.00, step: 0.05, val: 1.25, fmt: (v) => "$" + v.toFixed(2) },
        { id: "diam", label: "Transmission pipe diameter (in)", min: 8, max: 24, step: 2, val: 20, fmt: (v) => v + "\"" },
        { id: "head", label: "N+1 booster pump head (ft)", min: 20, max: 200, step: 5, val: 110, fmt: (v) => v + " ft" },
        { id: "share", label: "SPRWS blend share (% avg demand)", min: 15, max: 100, step: 1, val: 100, fmt: (v) => v + "%" },
        { id: "policy", label: "Water quality target bar", type: "select", val: 1, options: [[0, "EPA 2029 Legal Bar (PFOA <= 4 ppt)"], [1, "Denmark Best-in-Class (Sum-4-PFAS <= 2 ppt)"]] },
      ],
      presets: [
        { label: "Certified 20\" @ $1.25 Marginal", vals: { rate: 1.25, diam: 20, head: 110, share: 100, policy: 1 } },
        { label: "Certified @ SPRWS Retail ($6.72)", vals: { rate: 6.72, diam: 20, head: 110, share: 100, policy: 1 } },
        { label: "Denmark 2 ppt Blend (86%)", vals: { rate: 0.90, diam: 20, head: 105, share: 86, policy: 1 } },
        { label: "Naive 8\" Pipe (Fail)", vals: { rate: 2.50, diam: 8, head: 25, share: 25, policy: 0 } },
      ],
      evalWasm: (w, v) => w.eval_interconnect(v.rate, v.diam, v.head, v.share, v.policy),
    },
    east_metro: {
      title: "East Metro 3M Plume 5-City Branching Backbone",
      desc: "Test Washington County coalitions against $546M-$647M standalone bids, SPRWS wholesale pricing, and McCarrons's 42 MGD structural peak ceiling.",
      controls: [
        { id: "coalition", label: "Regional coalition", type: "select", val: 2, options: [[0, "Inner Plume (Oakdale + Lake Elmo, 45k)"], [1, "Core Plume (+ Woodbury, 128k)"], [2, "WashCo 4-City (+ Cottage Grove, 172k)"], [3, "Full 5-City (+ Hastings across river, 195k)"]] },
        { id: "rate", label: "SPRWS wholesale tariff ($/1,000 gal)", min: 0.50, max: 7.00, step: 0.05, val: 2.50, fmt: (v) => "$" + v.toFixed(2) },
        { id: "peak", label: "Peak demand served by backbone (%)", min: 30, max: 100, step: 1, val: 38, fmt: (v) => v + "%" },
        { id: "head", label: "Main booster head (ft)", min: 60, max: 220, step: 5, val: 155, fmt: (v) => v + " ft" },
        { id: "offset", label: "Trunk pipe size shift vs. certified (in)", min: -12, max: 12, step: 6, val: 0, fmt: (v) => (v >= 0 ? "+" : "") + v + "\"" },
      ],
      presets: [
        { label: "WashCo 4-City @ $2.50 Bulk", vals: { coalition: 2, rate: 2.50, peak: 38, head: 155, offset: 0 } },
        { label: "WashCo @ SPRWS Retail ($6.72)", vals: { coalition: 2, rate: 6.72, peak: 38, head: 155, offset: 0 } },
        { label: "Full 5-City (+ Hastings)", vals: { coalition: 3, rate: 2.50, peak: 39, head: 165, offset: 0 } },
        { label: "100% Peak Oversubscribed (Fail)", vals: { coalition: 3, rate: 2.50, peak: 100, head: 165, offset: 0 } },
        { label: "Undersized Trunks -12\" (Fail)", vals: { coalition: 2, rate: 2.50, peak: 38, head: 155, offset: -12 } },
      ],
      evalWasm: (w, v) => w.eval_east_metro(v.coalition, v.rate, v.peak, v.head, v.offset),
    },
    northeast_metro: {
      title: "Northeast Metro / White Bear Lake Aquifer Recovery",
      desc: "Balance annual base-load SPRWS conversion vs. summer peak well-shaving to hold White Bear Lake above DNR's 922.0 ft floor through an unseen 2012-style drought.",
      controls: [
        { id: "corridor", label: "Northeast Metro scope", type: "select", val: 0, options: [[0, "Met Council Phase I Core 5 Cities (83.4k)"], [1, "Phase I + Lino Lakes (+8.6 MGD, 102k)"]] },
        { id: "rate", label: "SPRWS wholesale tariff ($/1,000 gal)", min: 0.50, max: 7.00, step: 0.05, val: 2.50, fmt: (v) => "$" + v.toFixed(2) },
        { id: "annual", label: "Annual volume from SPRWS (%)", min: 20, max: 100, step: 1, val: 74, fmt: (v) => v + "%" },
        { id: "peak", label: "Summer peak from SPRWS (%)", min: 20, max: 100, step: 1, val: 34, fmt: (v) => v + "%" },
        { id: "head", label: "Main booster head (ft)", min: 60, max: 210, step: 5, val: 155, fmt: (v) => v + " ft" },
      ],
      presets: [
        { label: "Conjunctive Optimal ($95M, 13/13)", vals: { corridor: 0, rate: 2.50, annual: 74, peak: 34, head: 155 } },
        { label: "Full-Peak 100% ($174M)", vals: { corridor: 0, rate: 2.50, annual: 100, peak: 100, head: 135 } },
        { label: "Phase I + Lino Lakes", vals: { corridor: 1, rate: 2.50, annual: 68, peak: 32, head: 165 } },
        { label: "Naive 25% (WBL Crashes — Fail)", vals: { corridor: 0, rate: 2.50, annual: 25, peak: 44, head: 110 } },
      ],
      evalWasm: (w, v) => w.eval_northeast_metro(v.corridor, v.rate, v.annual, v.peak, v.head),
    },
    joint_powers: {
      title: "Non-Settlement Suburbs: Hybrid RO/GAC & Joint Powers",
      desc: "Balance RO split and membrane recovery against unseen +20% silica scaling, MCES sewer radium limits, and 4 deg C winter RO pressure across non-3M suburbs.",
      controls: [
        { id: "case_idx", label: "Non-settlement city / coalition", type: "select", val: 0, options: [[0, "Apple Valley Standalone (22 MGD, 55k)"], [1, "Apple Valley + Burnsville Joint-Powers (40 MGD, 120k)"], [2, "Stillwater 1-Plant Consolidated GAC (7 MGD, 21k)"], [3, "Brooklyn Park Hybrid RO/GAC (28 MGD, 84k)"]] },
        { id: "split", label: "Reverse Osmosis (RO) split (% flow)", min: 0, max: 100, step: 1, val: 62, fmt: (v) => v + "%" },
        { id: "rec", label: "RO membrane recovery (%)", min: 65, max: 92, step: 1, val: 82, fmt: (v) => v + "%" },
        { id: "brine", label: "MCES sewer brine fee ($/1,000 gal)", min: 2.0, max: 12.0, step: 0.25, val: 6.50, fmt: (v) => "$" + v.toFixed(2) },
      ],
      presets: [
        { label: "AV Hybrid RO/GAC (62% / 82%)", vals: { case_idx: 0, split: 62, rec: 82, brine: 6.50 } },
        { label: "AV + Burnsville 40 MGD Joint Powers", vals: { case_idx: 1, split: 50, rec: 82, brine: 6.50 } },
        { label: "Stillwater 1-Plant Pure GAC (0% RO)", vals: { case_idx: 2, split: 0, rec: 80, brine: 6.50 } },
        { label: "Brooklyn Park Hybrid (PFAS + Alpha)", vals: { case_idx: 3, split: 65, rec: 82, brine: 6.50 } },
        { label: "Naive 92% Brine Crank (Fail)", vals: { case_idx: 0, split: 100, rec: 92, brine: 6.50 } },
        { label: "Naive 0% RO on AV (Fail Radium)", vals: { case_idx: 0, split: 0, rec: 80, brine: 6.50 } },
      ],
      evalWasm: (w, v) => w.eval_joint_powers(v.case_idx, v.split, v.rec, v.brine),
    },
  };

  let wasmExports = null;
  const firstSbBtn = document.querySelector("[data-sb-model]");
  let activeSbModel = (firstSbBtn && firstSbBtn.dataset.sbModel) || "st_paul";
  const sbState = {};
  Object.keys(SB_SPECS).forEach((k) => {
    sbState[k] = {};
    SB_SPECS[k].controls.forEach((c) => {
      sbState[k][c.id] = c.val;
    });
  });

  function escHtml(s) {
    return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  }

  function readWasmJson(len) {
    const ptr = wasmExports.out_ptr();
    const bytes = new Uint8Array(wasmExports.memory.buffer, ptr, len);
    return JSON.parse(new TextDecoder("utf-8").decode(bytes));
  }

  function renderScoreGauge(containerEl, data, drawerId) {
    if (!containerEl || !data) return;
    const total = Math.max(1, data.total_checks || 1);
    const passed = data.passed_count || 0;
    const pct = Math.min(1, Math.max(0, passed / total));
    const circ = 163.36;
    const offset = circ * (1 - pct);
    const color = data.passed ? "#15803d" : pct >= 0.7 ? "#d97706" : "#b91c1c";
    const checks = Array.isArray(data.checks) ? data.checks : [];
    const failed = checks.filter((c) => !c.passed);
    const holdFails = failed.filter((c) => c.holdout).length;
    const headline = data.passed
      ? "All " + total + " checks pass — stress-test certified"
      : failed.length + " of " + total + " checks failing" + (holdFails > 0 ? " (" + holdFails + " hidden stress " + (holdFails === 1 ? "test" : "tests") + ")" : "");
    const dotsHtml = checks.map((c, idx) => {
      const cls = "sb-dot " + (c.passed ? "sb-dot-pass" : "sb-dot-fail") + (c.holdout ? " sb-dot-hold" : "");
      const tip = (c.holdout ? "[Stress Test] " : "") + c.name + ": " + c.actual.toFixed(1) + " " + (c.unit || "") + " (" + c.op + " " + c.threshold.toFixed(1) + ")";
      return '<button type="button" class="' + cls + '" data-open-drawer="' + escHtml(drawerId) + '" title="' + escHtml(tip) + '" aria-label="' + escHtml(tip) + '">' + (c.passed ? "&#10003;" : "&#10005;") + '<span class="sr-only">' + (idx + 1) + '</span></button>';
    }).join("");
    containerEl.innerHTML =
      '<div class="sb-gauge-ring-wrap">' +
        '<svg class="sb-gauge-svg" viewBox="0 0 64 64" aria-hidden="true">' +
          '<circle class="sb-gauge-bg" cx="32" cy="32" r="26"></circle>' +
          '<circle class="sb-gauge-arc" cx="32" cy="32" r="26" style="stroke:' + color + ';stroke-dasharray:' + circ + ';stroke-dashoffset:' + offset.toFixed(2) + '"></circle>' +
        '</svg>' +
        '<div class="sb-gauge-num mono" style="color:' + color + '">' + passed + '/' + total + '</div>' +
      '</div>' +
      '<div class="sb-gauge-info">' +
        '<div class="sb-gauge-title">' + escHtml(headline) + '</div>' +
        '<div class="sb-dot-strip">' + dotsHtml + '</div>' +
        '<div class="small muted">Green = pass · Red = fail · Dashed ring = hidden stress test (click any dot to inspect math)</div>' +
      '</div>';
    containerEl.querySelectorAll("[data-open-drawer]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const dr = document.getElementById(btn.dataset.openDrawer);
        if (dr) {
          dr.open = true;
          dr.scrollIntoView({ behavior: "smooth", block: "nearest" });
        }
      });
    });
  }

  function syncActivePresetBtns(modelId) {
    const spec = SB_SPECS[modelId];
    const presetsEl = document.getElementById("sb-presets");
    if (!spec || !presetsEl) return;
    const st = sbState[modelId] || {};
    Array.from(presetsEl.querySelectorAll("[data-sb-preset-idx]")).forEach((btn) => {
      const p = spec.presets[Number(btn.dataset.sbPresetIdx)];
      if (!p || !p.vals) return;
      const match = Object.keys(p.vals).every((k) => Math.abs(Number(st[k]) - Number(p.vals[k])) < 1e-6);
      btn.classList.toggle("active", match);
    });
  }

  function renderSandboxControls(modelId) {
    const spec = SB_SPECS[modelId];
    const titleEl = document.getElementById("sb-model-title");
    const descEl = document.getElementById("sb-model-desc");
    const presetsEl = document.getElementById("sb-presets");
    const controlsEl = document.getElementById("sb-controls");
    if (!spec || !controlsEl) return;

    titleEl.textContent = spec.title;
    descEl.textContent = spec.desc;

    presetsEl.innerHTML = "";
    spec.presets.forEach((p, idx) => {
      const btn = document.createElement("button");
      btn.type = "button";
      const isTrap = /fail|status quo|0%|no |naive|cut|under/i.test(p.label || "");
      btn.className = "chip" + (isTrap ? " chip-trap" : "");
      btn.dataset.sbPresetIdx = String(idx);
      btn.textContent = p.label;
      btn.addEventListener("click", () => {
        Object.assign(sbState[modelId], p.vals);
        renderSandboxControls(modelId);
        runSandboxEval();
      });
      presetsEl.appendChild(btn);
    });
    syncActivePresetBtns(modelId);

    controlsEl.innerHTML = "";
    spec.controls.forEach((c) => {
      const wrap = document.createElement("div");
      wrap.className = "sb-ctrl";
      const cur = sbState[modelId][c.id];
      if (c.type === "select") {
        wrap.innerHTML = '<div class="sb-ctrl-head"><label for="sb-c-' + c.id + '">' + escHtml(c.label) + '</label></div>';
        const sel = document.createElement("select");
        sel.id = "sb-c-" + c.id;
        c.options.forEach(([ov, ol]) => {
          const opt = document.createElement("option");
          opt.value = String(ov);
          opt.textContent = ol;
          if (Number(ov) === Number(cur)) opt.selected = true;
          sel.appendChild(opt);
        });
        sel.addEventListener("change", () => {
          sbState[modelId][c.id] = Number(sel.value);
          syncActivePresetBtns(modelId);
          runSandboxEval();
        });
        wrap.appendChild(sel);
      } else {
        const valSpanId = "sb-v-" + c.id;
        wrap.innerHTML = '<div class="sb-ctrl-head"><label for="sb-c-' + c.id + '">' + escHtml(c.label) + '</label><span class="sb-ctrl-val mono" id="' + valSpanId + '">' + escHtml(c.fmt(cur)) + '</span></div>';
        const inp = document.createElement("input");
        inp.type = "range";
        inp.id = "sb-c-" + c.id;
        inp.min = String(c.min);
        inp.max = String(c.max);
        inp.step = String(c.step);
        inp.value = String(cur);
        inp.addEventListener("input", () => {
          const nv = Number(inp.value);
          sbState[modelId][c.id] = nv;
          const vs = document.getElementById(valSpanId);
          if (vs) vs.textContent = c.fmt(nv);
          syncActivePresetBtns(modelId);
          runSandboxEval();
        });
        wrap.appendChild(inp);
      }
      controlsEl.appendChild(wrap);
    });
  }

  const sbResetBtn = document.getElementById("sb-reset-btn");
  if (sbResetBtn) {
    sbResetBtn.addEventListener("click", () => {
      const spec = SB_SPECS[activeSbModel];
      if (!spec) return;
      if (spec.presets && spec.presets.length > 0 && spec.presets[0].vals) {
        Object.assign(sbState[activeSbModel], spec.presets[0].vals);
      } else {
        spec.controls.forEach((c) => { sbState[activeSbModel][c.id] = c.val; });
      }
      renderSandboxControls(activeSbModel);
      runSandboxEval();
    });
  }

  function runSandboxEval() {
    if (!wasmExports) return;
    const spec = SB_SPECS[activeSbModel];
    if (!spec || !sbState[activeSbModel]) return;
    const t0 = performance.now();
    const len = spec.evalWasm(wasmExports, sbState[activeSbModel]);
    const data = readWasmJson(len);
    const dt = performance.now() - t0;

    const verdict = document.getElementById("sb-verdict-pill");
    const meta = document.getElementById("sb-eval-meta");
    if (verdict) {
      verdict.className = "pill mono " + (data.passed ? "pill-pass" : "pill-fail");
      verdict.textContent = (data.passed ? "PASS " : "FAIL ") + data.passed_count + "/" + data.total_checks;
    }
    if (meta) {
      meta.textContent = "Rust WASM evaluated all " + data.total_checks + " code & unseen holdout checks in " + dt.toFixed(2) + " ms";
    }

    renderScoreGauge(document.getElementById("sb-gauge-strip"), data, "sb-checks-drawer");

    const plainEl = document.getElementById("sb-plain-summary");
    if (plainEl) {
      plainEl.hidden = false;
      if (data.passed) {
        plainEl.className = "sb-plain-summary sb-plain-pass";
        plainEl.textContent = "Verdict: All " + data.total_checks + " safety, engineering, and household-bill checks pass — including hidden stress tests.";
      } else {
        const failed = (data.checks || []).filter((c) => !c.passed);
        const holdFails = failed.filter((c) => c.holdout).length;
        const names = failed.slice(0, 2).map((c) => c.name).join(", ");
        const extra = failed.length > 2 ? " (+" + (failed.length - 2) + " more)" : "";
        const stressNote = holdFails > 0 ? " (including " + holdFails + " hidden stress " + (holdFails === 1 ? "test" : "tests") + ")" : "";
        plainEl.className = "sb-plain-summary sb-plain-fail";
        plainEl.textContent = "Verdict: " + failed.length + " of " + data.total_checks + " checks failed" + stressNote + ": " + names + extra + ". Adjust sliders or pick a certified preset to see a passing design.";
      }
    }

    const kpisEl = document.getElementById("sb-kpis");
    if (kpisEl) {
      kpisEl.innerHTML = data.kpis.map((k) =>
        '<div class="sb-kpi"><div class="sb-kpi-lbl">' + escHtml(k.label) + '</div><div class="sb-kpi-val mono">' + escHtml(k.value) + '</div><div class="sb-kpi-sub">' + escHtml(k.sub) + '</div></div>'
      ).join("");
    }

    const barsEl = document.getElementById("sb-bars");
    if (barsEl && data.bars) {
      barsEl.innerHTML = data.bars.map((b) => {
        const vmax = Math.max(b.now, b.val, b.bar, 0.001) * 1.08;
        const pctVal = Math.min(100, Math.max(0, (b.val / vmax) * 100));
        const pctBar = Math.min(100, Math.max(0, (b.bar / vmax) * 100));
        const fill = data.passed ? "#0d6832" : "#c83232";
        return '<div class="sb-bar-row"><span class="small"><strong>' + escHtml(b.label) + '</strong></span><div class="sb-bar-track"><div class="sb-bar-fill" style="width:' + pctVal.toFixed(1) + '%;background:' + fill + '"></div><div class="sb-bar-mark" style="left:' + pctBar.toFixed(1) + '%" title="' + escHtml(b.bar_lbl) + '"></div></div><span class="mono small" style="text-align:right">' + escHtml(b.bar_lbl) + '</span></div>';
      }).join("");
    }

    const tbody = document.getElementById("sb-checks-body");
    if (tbody) {
      tbody.innerHTML = data.checks.map((c) => {
        const rowCls = c.passed ? "" : "sb-row-fail";
        const kind = c.holdout ? '<span class="pill pill-warn mono">HOLDOUT</span>' : '<span class="pill pill-group mono">CODE</span>';
        const res = c.passed ? '<span class="pill pill-pass mono">PASS</span>' : '<span class="pill pill-fail mono">FAIL</span>';
        return '<tr class="' + rowCls + '"><td>' + kind + '</td><td><strong>' + escHtml(c.name) + '</strong></td><td class="num mono">' + c.actual.toFixed(2) + ' ' + escHtml(c.unit) + '</td><td class="num mono">' + escHtml(c.op) + ' ' + c.threshold.toFixed(2) + ' ' + escHtml(c.unit) + '</td><td>' + res + '</td><td class="small muted">' + escHtml(c.note) + '</td></tr>';
      }).join("");
    }
  }

  function selectSandboxModel(modelId, pushHash) {
    const hasBtn = !!document.querySelector('[data-sb-model="' + modelId + '"]');
    if (!SB_SPECS[modelId] && !hasBtn) return;
    activeSbModel = modelId;
    document.querySelectorAll("[data-sb-model]").forEach((btn) => {
      const on = btn.dataset.sbModel === modelId;
      btn.classList.toggle("active", on);
      btn.setAttribute("aria-selected", on ? "true" : "false");
    });
    if (SB_SPECS[modelId]) {
      renderSandboxControls(modelId);
      runSandboxEval();
    }
    if (pushHash) history.replaceState(null, "", "#sandbox/" + modelId);
  }

  document.querySelectorAll("[data-sb-model]").forEach((btn) => {
    btn.addEventListener("click", () => selectSandboxModel(btn.dataset.sbModel, true));
  });
  document.querySelectorAll("[data-jump-sandbox]").forEach((a) => {
    a.addEventListener("click", (e) => {
      e.preventDefault();
      const mid = a.dataset.jumpSandbox;
      showView("sandbox", false);
      selectSandboxModel(mid, true);
      window.scrollTo({ top: 0, behavior: "instant" });
    });
  });

  function registerDynamicCorridorSpecs() {
    if (!wasmExports || typeof wasmExports.corridor_count !== "function") return;
    const pageModels = new Set(
      Array.from(document.querySelectorAll("[data-sb-model]"))
        .map((b) => b.dataset.sbModel)
        .filter((id) => id && !SB_SPECS[id])
    );
    if (pageModels.size === 0) return;

    const total = wasmExports.corridor_count();
    for (let idx = 0; idx < total; idx++) {
      const len = wasmExports.corridor_meta(idx);
      const meta = readWasmJson(len);
      if (!meta || !pageModels.has(meta.id)) continue;
      const corridorIdx = idx;
      SB_SPECS[meta.id] = {
        title: meta.title,
        desc: meta.desc,
        controls: meta.controls.map((c) => {
          const dec = typeof c.decimals === "number" ? c.decimals : 1;
          const unit = c.unit || "";
          return {
            id: c.id,
            label: c.label,
            min: c.min,
            max: c.max,
            step: c.step,
            val: c.val,
            fmt: (v) => Number(v).toFixed(dec) + unit,
          };
        }),
        presets: meta.presets || [],
        evalWasm: (w, v) =>
          w.eval_corridor(
            corridorIdx,
            Number(v.p0 || 0),
            Number(v.p1 || 0),
            Number(v.p2 || 0),
            Number(v.p3 || 0),
            Number(v.p4 || 0)
          ),
      };
      sbState[meta.id] = {};
      SB_SPECS[meta.id].controls.forEach((c) => {
        sbState[meta.id][c.id] = c.val;
      });
      pageModels.delete(meta.id);
      if (pageModels.size === 0) break;
    }
  }

  async function initWasmSandbox() {
    const pill = document.getElementById("sb-engine-pill");
    const fb = document.getElementById("sb-fallback");
    const ws = document.getElementById("sb-workspace");
    if (SB_SPECS[activeSbModel]) {
      renderSandboxControls(activeSbModel);
    }
    try {
      const sbEl = document.getElementById("view-sandbox");
      const wasmSrc = (sbEl && sbEl.dataset.wasmSrc) || "explorer.wasm";
      const resp = await fetch(wasmSrc);
      if (!resp.ok) throw new Error("HTTP " + resp.status);
      const bytes = await resp.arrayBuffer();
      const { instance } = await WebAssembly.instantiate(bytes, {});
      wasmExports = instance.exports;
      registerDynamicCorridorSpecs();
      window.dispatchEvent(new Event("aw-wasm-ready"));
      if (pill) {
        pill.className = "pill pill-pass mono";
        pill.textContent = "Rust WASM Active · Zero Drift";
      }
      if (fb) fb.hidden = true;
      if (ws) ws.hidden = false;
      renderSandboxControls(activeSbModel);
      runSandboxEval();
    } catch (err) {
      if (pill) {
        pill.className = "pill pill-warn mono";
        pill.textContent = "WASM Offline (HTTP required)";
      }
      if (fb) fb.hidden = false;
      if (ws) ws.hidden = true;
      const msg = document.getElementById("sb-fallback-msg");
      if (msg) {
        msg.textContent = "Could not load explorer.wasm (" + err.message + "). Open via GitHub Pages or a local HTTP server in site/ (browsers block fetch() on file://).";
      }
    }
  }

  const stateJump = document.getElementById("state-jump");
  if (stateJump) {
    stateJump.addEventListener("change", () => {
      if (stateJump.value) {
        window.location.href = stateJump.value;
      }
    });
  }

  // National Pyramid Directory (states.html) filtering & sorting
  const dirTable = document.getElementById("dir-table");
  if (dirTable) {
    let dirTier = "all";
    let dirClimate = "all";
    const dirSearch = document.getElementById("dir-search");
    const dirTbody = document.getElementById("dir-tbody");
    const dirEmpty = document.getElementById("dir-empty");
    let sortKey = "severity";
    let sortAsc = false;

    function applyDirFilter() {
      const q = (dirSearch ? dirSearch.value : "").trim().toLowerCase();
      let shown = 0;
      document.querySelectorAll("[data-dir-row]").forEach((row) => {
        const okTier = dirTier === "all" || row.dataset.tier === dirTier;
        const okClim = dirClimate === "all" || row.dataset.climate === dirClimate;
        const okQ = !q || (row.dataset.search || "").includes(q);
        const vis = okTier && okClim && okQ;
        row.hidden = !vis;
        if (vis) shown++;
      });
      if (dirEmpty) dirEmpty.hidden = shown > 0;
    }

    const sortBtns = Array.from(document.querySelectorAll("[data-dir-sort]"));
    function runDirSort(key, asc) {
      sortKey = key;
      sortAsc = asc;
      sortBtns.forEach((b) => {
        const active = b.dataset.dirSort === key;
        b.classList.toggle("sort-active", active);
        const th = b.closest("th");
        if (th) {
          if (active) th.setAttribute("aria-sort", sortAsc ? "ascending" : "descending");
          else th.removeAttribute("aria-sort");
        }
        const arrow = b.querySelector(".sort-arrow");
        if (arrow) arrow.textContent = active ? (sortAsc ? "\u2191" : "\u2193") : "\u2195";
      });
      const rows = Array.from(dirTbody.querySelectorAll("[data-dir-row]"));
      rows.sort((a, b) => {
        if (key === "name") {
          const va = a.dataset.sortName || "";
          const vb = b.dataset.sortName || "";
          return sortAsc ? va.localeCompare(vb) : vb.localeCompare(va);
        }
        const attr = "sort" + key.charAt(0).toUpperCase() + key.slice(1);
        const na = parseFloat(a.dataset[attr] || "-1");
        const nb = parseFloat(b.dataset[attr] || "-1");
        if (na < 0 && nb < 0) return (a.dataset.sortName || "").localeCompare(b.dataset.sortName || "");
        if (na < 0) return 1;
        if (nb < 0) return -1;
        if (na === nb) return (a.dataset.sortName || "").localeCompare(b.dataset.sortName || "");
        return sortAsc ? na - nb : nb - na;
      });
      rows.forEach((r) => dirTbody.appendChild(r));
    }

    function setDirTier(t) {
      dirTier = t;
      document.querySelectorAll("[data-dir-tier-chip]").forEach((b) => {
        b.classList.toggle("active", b.dataset.dirTierChip === t);
      });
      document.querySelectorAll("[data-dir-tier]").forEach((b) => {
        b.classList.toggle("active", b.dataset.dirTier === t);
      });
      applyDirFilter();
    }

    document.querySelectorAll("[data-dir-lens]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const lens = btn.dataset.dirLens;
        document.querySelectorAll("[data-dir-lens]").forEach((b) => {
          b.classList.toggle("active", b === btn);
        });
        runDirSort(lens, false);
      });
    });

    document.querySelectorAll("[data-dir-tier-chip]").forEach((btn) => {
      btn.addEventListener("click", () => setDirTier(btn.dataset.dirTierChip));
    });
    document.querySelectorAll("[data-dir-tier]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const t = btn.dataset.dirTier;
        setDirTier(dirTier === t ? "all" : t);
      });
    });
    document.querySelectorAll("[data-dir-climate]").forEach((btn) => {
      btn.addEventListener("click", () => {
        dirClimate = btn.dataset.dirClimate;
        document.querySelectorAll("[data-dir-climate]").forEach((b) => {
          b.classList.toggle("active", b.dataset.dirClimate === dirClimate);
        });
        applyDirFilter();
      });
    });
    if (dirSearch) dirSearch.addEventListener("input", applyDirFilter);

    sortBtns.forEach((btn) => {
      btn.addEventListener("click", () => {
        const key = btn.dataset.dirSort;
        const nextAsc = sortKey === key ? !sortAsc : key === "name";
        document.querySelectorAll("[data-dir-lens]").forEach((b) => {
          b.classList.toggle("active", b.dataset.dirLens === key && !nextAsc);
        });
        runDirSort(key, nextAsc);
      });
    });
  }

  // Interactive U.S. Tile Map (50 States + DC & PR)
  const usMapSvg = document.getElementById("us-map-svg");
  if (usMapSvg) {
    const tiles = Array.from(usMapSvg.querySelectorAll("[data-us-tile]"));
    const readout = document.getElementById("us-map-readout");
    const mapLensBtns = Array.from(document.querySelectorAll("[data-map-lens]"));
    const RAMP = [
      { bg: "#d8eadb", fg: "#14191f" },
      { bg: "#e8d8b0", fg: "#14191f" },
      { bg: "#e69a38", fg: "#14191f" },
      { bg: "#dc5328", fg: "#ffffff" },
      { bg: "#b91c1c", fg: "#ffffff" }
    ];
    const LENS_META = {
      severity: { attr: "mSeverity", lbl: "lblSeverity", title: "Priority Score", stops: [41, 47, 54, 62], fmt: (v) => v.toFixed(0) },
      pfas: { attr: "mPfas", lbl: "lblPfas", title: "PFAS > EPA MCL", stops: [1, 8, 18, 35], fmt: (v) => v.toFixed(0) + "%" },
      lead: { attr: "mLead", lbl: "lblLead", title: "Lead Lines / 1k", stops: [3, 10, 22, 35], fmt: (v) => v.toFixed(0) },
      health: { attr: "mHealth", lbl: "lblHealth", title: "CWS Health Violations", stops: [1, 3, 6, 11], fmt: (v) => v.toFixed(1) + "%" },
      need: { attr: "mNeed", lbl: "lblNeed", title: "20-Yr Backlog / Person", stops: [2200, 3000, 3800, 4800], fmt: (v) => "$" + (v / 1000).toFixed(1) + "k" },
      wells: { attr: "mWells", lbl: "lblWells", title: "Unregulated Private Wells", stops: [6, 13, 21, 30], fmt: (v) => v.toFixed(0) + "%" },
      home: { attr: "mHome", lbl: "lblHome", title: "Home Use", stops: [230, 280, 340, 440], fmt: (v) => Math.round(v) + "L" }
    };
    let activeLens = "severity";

    function colorFor(val, stops) {
      if (!Number.isFinite(val) || val < 0) return { bg: "#eceae4", fg: "#66707d" };
      for (let i = 0; i < stops.length; i++) {
        if (val < stops[i]) return RAMP[i];
      }
      return RAMP[RAMP.length - 1];
    }

    function applyMapLens(lens) {
      activeLens = LENS_META[lens] ? lens : "severity";
      const cfg = LENS_META[activeLens];
      mapLensBtns.forEach((b) => b.classList.toggle("active", b.dataset.mapLens === activeLens));
      tiles.forEach((tile) => {
        const raw = parseFloat(tile.dataset[cfg.attr] || "-1");
        const c = colorFor(raw, cfg.stops);
        const rect = tile.querySelector(".us-tile-rect");
        const code = tile.querySelector(".us-tile-code");
        const val = tile.querySelector(".us-tile-val");
        if (rect) rect.setAttribute("fill", c.bg);
        if (code) code.setAttribute("fill", c.fg);
        if (val) {
          val.setAttribute("fill", c.fg);
          val.textContent = Number.isFinite(raw) && raw >= 0 ? cfg.fmt(raw) : "—";
        }
      });
    }

    const previewEl = document.getElementById("us-map-preview");
    const randomBtn = document.getElementById("us-map-random");
    let selectedTile = tiles.find((t) => t.dataset.short === "MN") || tiles[0] || null;

    function renderMapPreview(tile) {
      if (!tile) return;
      const cfg = LENS_META[activeLens];
      const lbl = tile.dataset[cfg.lbl] || "—";
      if (readout) {
        readout.innerHTML =
          "<strong>" + escHtml(tile.dataset.state || "") + "</strong> " +
          "<span class=\"mono\">(" + escHtml(tile.dataset.rank || "") + " of 52)</span> — " +
          escHtml(cfg.title) + ": <strong class=\"mono\">" + escHtml(lbl) + "</strong> · Top issue: " +
          escHtml(tile.dataset.driver || "");
      }
      if (!previewEl) return;
      const href = tile.getAttribute("href") || "#";
      const sevScore = parseFloat(tile.dataset.mSeverity || "0");
      const badgeCls = sevScore >= 58 ? "pill-fail" : sevScore >= 46 ? "pill-warn" : "pill-pass";
      const badgeTxt = sevScore >= 58 ? "HIGH PRIORITY" : sevScore >= 46 ? "ELEVATED RISK" : "MODERATE RISK";
      const stats = [
        { k: "health", label: "Health Violations", val: tile.dataset.lblHealth || "—" },
        { k: "pfas", label: "PFAS > EPA Limit", val: tile.dataset.lblPfas || "—" },
        { k: "lead", label: "Lead Pipes / 1k", val: tile.dataset.lblLead || "—" },
        { k: "need", label: "20-Yr Backlog", val: tile.dataset.lblNeed || "—" },
        { k: "wells", label: "Private Wells", val: tile.dataset.lblWells || "—" },
        { k: "home", label: "Home Water Use", val: tile.dataset.lblHome || "—" },
      ];
      previewEl.innerHTML =
        '<div class="map-prev-head">' +
          '<div>' +
            '<div class="map-prev-kicker mono">' + escHtml(tile.dataset.short || "") + ' · Priority ' + escHtml(tile.dataset.rank || "") + ' of 52</div>' +
            '<h3 class="map-prev-title">' + escHtml(tile.dataset.state || "") + '</h3>' +
          '</div>' +
          '<span class="pill ' + badgeCls + ' mono">' + badgeTxt + '</span>' +
        '</div>' +
        '<div class="map-prev-driver"><strong>Top driver:</strong> ' + escHtml(tile.dataset.driver || "") + ' <span class="mono muted">(' + escHtml(tile.dataset.lblSeverity || "") + ')</span></div>' +
        '<div class="map-prev-grid">' +
          stats.map((s) =>
            '<div class="map-prev-stat' + (activeLens === s.k ? ' active' : '') + '">' +
              '<span class="map-prev-lbl">' + escHtml(s.label) + '</span>' +
              '<strong class="mono">' + escHtml(s.val) + '</strong>' +
            '</div>'
          ).join("") +
        '</div>' +
        '<div class="map-prev-actions">' +
          '<a class="zip-hero-btn map-prev-btn" href="' + escHtml(href) + '">Open ' + escHtml(tile.dataset.state || "") + ' Report Card &rarr;</a>' +
          '<a class="chip" href="' + escHtml(href) + '#sandbox">Play Fix Simulator &rarr;</a>' +
        '</div>';
    }

    function selectMapTile(tile) {
      if (!tile) return;
      selectedTile = tile;
      tiles.forEach((t) => t.classList.toggle("tile-selected", t === tile));
      renderMapPreview(tile);
    }

    mapLensBtns.forEach((btn) => {
      btn.addEventListener("click", () => {
        applyMapLens(btn.dataset.mapLens);
        if (selectedTile) renderMapPreview(selectedTile);
      });
    });
    tiles.forEach((tile) => {
      tile.addEventListener("mouseenter", () => renderMapPreview(tile));
      tile.addEventListener("focus", () => renderMapPreview(tile));
      tile.addEventListener("click", (e) => {
        if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
        if (selectedTile !== tile) {
          e.preventDefault();
          selectMapTile(tile);
        }
      });
    });
    if (usMapSvg) {
      usMapSvg.addEventListener("mouseleave", () => {
        if (selectedTile) renderMapPreview(selectedTile);
      });
    }
    if (randomBtn && tiles.length > 1) {
      randomBtn.addEventListener("click", () => {
        const pool = tiles.filter((t) => t !== selectedTile);
        const pick = pool[Math.floor(Math.random() * pool.length)];
        selectMapTile(pick);
      });
    }
    if (selectedTile) selectMapTile(selectedTile);
  }

  // National City Tap Explorer
  const ncTbody = document.getElementById("nc-tbody");
  if (ncTbody) {
    const ncSearch = document.getElementById("nc-search");
    const ncEmpty = document.getElementById("nc-empty");
    const ncShowAll = document.getElementById("nc-show-all");
    const ncSortBtns = Array.from(document.querySelectorAll("[data-nc-sort]"));
    let ncFilter = "all";
    let ncExpanded = false;
    let ncSortKey = "";
    let ncSortAsc = false;

    function applyNcFilters() {
      const q = (ncSearch ? ncSearch.value : "").trim().toLowerCase();
      const filtering = ncFilter !== "all" || q.length > 0 || ncExpanded;
      let shown = 0;
      let matchingTotal = 0;
      Array.from(ncTbody.querySelectorAll("[data-nc-row]")).forEach((row) => {
        const okFilter =
          ncFilter === "all" ||
          (ncFilter === "pfas" && row.dataset.ncPfas === "1") ||
          (ncFilter === "lead5" && row.dataset.ncLead5 === "1") ||
          (ncFilter === "lead10" && row.dataset.ncLead10 === "1") ||
          (ncFilter === "vio" && row.dataset.ncVio === "1") ||
          (ncFilter === "fail" && row.dataset.ncFail === "1");
        const okQ = !q || (row.dataset.ncSearch || "").includes(q);
        const matched = okFilter && okQ;
        if (matched) matchingTotal++;
        const vis = matched && (filtering || matchingTotal <= 25);
        row.hidden = !vis;
        if (vis) shown++;
      });
      if (ncEmpty) ncEmpty.hidden = shown > 0;
      if (ncShowAll) {
        if (ncFilter !== "all" || q.length > 0 || matchingTotal <= 25) {
          ncShowAll.hidden = true;
        } else {
          ncShowAll.hidden = false;
          ncShowAll.textContent = ncExpanded
            ? "Show top 25 priority cities"
            : "Show all " + matchingTotal + " cities";
        }
      }
    }

    document.querySelectorAll("[data-nc-filter]").forEach((btn) => {
      btn.addEventListener("click", () => {
        ncFilter = btn.dataset.ncFilter;
        document.querySelectorAll("[data-nc-filter]").forEach((b) => {
          b.classList.toggle("active", b === btn);
        });
        applyNcFilters();
      });
    });
    if (ncSearch) ncSearch.addEventListener("input", applyNcFilters);
    if (ncShowAll) {
      ncShowAll.addEventListener("click", () => {
        ncExpanded = !ncExpanded;
        applyNcFilters();
      });
    }
    ncSortBtns.forEach((btn) => {
      btn.addEventListener("click", () => {
        const key = btn.dataset.ncSort;
        ncSortAsc = ncSortKey === key ? !ncSortAsc : key === "name";
        ncSortKey = key;
        ncSortBtns.forEach((b) => {
          const on = b.dataset.ncSort === key;
          b.classList.toggle("sort-active", on);
          const arrow = b.querySelector(".sort-arrow");
          if (arrow) arrow.textContent = on ? (ncSortAsc ? "\u2191" : "\u2193") : "\u2195";
        });
        const rows = Array.from(ncTbody.querySelectorAll("[data-nc-row]"));
        rows.sort((a, b) => {
          if (key === "name") {
            return ncSortAsc
              ? (a.dataset.ncName || "").localeCompare(b.dataset.ncName || "")
              : (b.dataset.ncName || "").localeCompare(a.dataset.ncName || "");
          }
          const attr = key === "pop" ? "ncPop" : key === "lead" ? "ncLead" : "ncPfasVal";
          const na = parseFloat(a.dataset[attr] || "-1");
          const nb = parseFloat(b.dataset[attr] || "-1");
          if (na < 0 && nb < 0) return (a.dataset.ncName || "").localeCompare(b.dataset.ncName || "");
          if (na < 0) return 1;
          if (nb < 0) return -1;
          return ncSortAsc ? na - nb : nb - na;
        });
        rows.forEach((r) => ncTbody.appendChild(r));
        applyNcFilters();
      });
    });
  }

  // National Comparison & Federal Funding Allocator (site/index.html)
  const natDataEl = document.getElementById("nat-tool-data");
  if (natDataEl) {
    let natRows = [];
    try {
      natRows = JSON.parse(natDataEl.textContent || "[]");
    } catch (_) {
      natRows = [];
    }
    const byId = {};
    natRows.forEach((r) => { byId[r.id] = r; });
    const coreRows = natRows.filter((r) => !r.overlay);
    const tribalRow = natRows.find((r) => r.overlay) || null;

    // Mode tabs (Allocator vs. Head-to-Head Comparator)
    document.querySelectorAll("[data-nt-tab]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const target = btn.dataset.ntTab;
        document.querySelectorAll("[data-nt-tab]").forEach((b) => {
          const on = b.dataset.ntTab === target;
          b.classList.toggle("active", on);
          b.setAttribute("aria-selected", on ? "true" : "false");
        });
        document.querySelectorAll("[data-nt-panel]").forEach((p) => {
          p.hidden = p.dataset.ntPanel !== target;
        });
      });
    });

    function fmtPop(n) {
      if (!n || n <= 0) return "—";
      if (n >= 1e6) return (n / 1e6).toFixed(2) + "M";
      if (n >= 1e3) return Math.round(n / 1e3).toLocaleString() + "k";
      return String(Math.round(n));
    }

    function fmtDollarsM(m) {
      if (m >= 1000) return "$" + (m / 1000).toFixed(2) + "B";
      if (m >= 100) return "$" + m.toFixed(0) + "M";
      return "$" + m.toFixed(1) + "M";
    }

    // ---- Part A: Federal Funding Allocator ----
    const budgetEl = document.getElementById("nt-budget");
    const tribalEl = document.getElementById("nt-tribal");
    const wNeedEl = document.getElementById("nt-w-need");
    const wHealthEl = document.getElementById("nt-w-health");
    const wPfasEl = document.getElementById("nt-w-pfas");
    const wLeadEl = document.getElementById("nt-w-lead");
    const wEquityEl = document.getElementById("nt-w-equity");
    const regEffEl = document.getElementById("nt-regional-eff");
    const allocSearchEl = document.getElementById("nt-alloc-search");
    const ntExportBtn = document.getElementById("nt-export-csv");
    let allocSort = "alloc";
    let lastAllocResults = [];

    const sumCore = (fn) => coreRows.reduce((acc, r) => acc + Math.max(0, fn(r)), 0) || 1;
    const totNeedCore = sumCore((r) => r.need_bn);
    const totHealthCore = sumCore((r) => r.hb_cws + 1.5 * r.sv_cws);
    const totPfasCore = sumCore((r) => r.pfas_pop);
    const totLeadCore = sumCore((r) => r.lead);
    const totEquityCore = sumCore((r) => (r.pop > 0 ? (r.need_bn * 1e9) / r.pop : 0));
    const totBaseSrfM = natRows.reduce((a, r) => a + (r.srf_base_m || 0), 0);

    const ALLOC_PRESETS = {
      cliff: { budget: 1.1, tribal: 2.0, need: 100, health: 0, pfas: 0, lead: 0, equity: 0, reg: false },
      fy26: { budget: 7.1, tribal: 2.0, need: 80, health: 0, pfas: 15, lead: 5, equity: 0, reg: true },
      health: { budget: 15.0, tribal: 3.5, need: 35, health: 25, pfas: 20, lead: 15, equity: 5, reg: true },
      lead: { budget: 20.0, tribal: 3.0, need: 20, health: 10, pfas: 10, lead: 60, equity: 0, reg: true },
      half: { budget: 32.0, tribal: 4.0, need: 45, health: 20, pfas: 15, lead: 15, equity: 5, reg: true },
    };

    function effBacklogBn(r, useReg) {
      if (!useReg || !r.l4_base_m || r.l4_base_m <= 0) return r.need_bn;
      const eff = Math.min(0.25, Math.max(0, (r.l4_saved_m || 0) / r.l4_base_m));
      return r.need_bn * (1 - eff);
    }

    function renderAllocator() {
      const budgetBn = parseFloat(budgetEl.value || "15");
      const tribalPct = parseFloat(tribalEl.value || "3.5");
      const useReg = !!(regEffEl && regEffEl.checked);
      const rawW = {
        need: parseFloat(wNeedEl.value || "0"),
        health: parseFloat(wHealthEl.value || "0"),
        pfas: parseFloat(wPfasEl.value || "0"),
        lead: parseFloat(wLeadEl.value || "0"),
        equity: parseFloat(wEquityEl.value || "0"),
      };
      const wSum = rawW.need + rawW.health + rawW.pfas + rawW.lead + rawW.equity;
      const w = wSum > 0
        ? { need: rawW.need / wSum, health: rawW.health / wSum, pfas: rawW.pfas / wSum, lead: rawW.lead / wSum, equity: rawW.equity / wSum }
        : { need: 1, health: 0, pfas: 0, lead: 0, equity: 0 };

      const setTxt = (id, t) => { const el = document.getElementById(id); if (el) el.textContent = t; };
      setTxt("nt-v-budget", "$" + budgetBn.toFixed(1) + "B/yr");
      setTxt("nt-v-tribal", tribalPct.toFixed(1) + "%");
      setTxt("nt-v-w-need", Math.round(w.need * 100) + "%");
      setTxt("nt-v-w-health", Math.round(w.health * 100) + "%");
      setTxt("nt-v-w-pfas", Math.round(w.pfas * 100) + "%");
      setTxt("nt-v-w-lead", Math.round(w.lead * 100) + "%");
      setTxt("nt-v-w-equity", Math.round(w.equity * 100) + "%");

      const totalBudgetM = budgetBn * 1000.0;
      const tribalAwardM = tribalRow ? totalBudgetM * (tribalPct / 100.0) : 0;
      const coreBudgetM = totalBudgetM - tribalAwardM;

      const results = natRows.map((r) => {
        let awardM = 0;
        let needOnlyM = 0;
        if (r.overlay) {
          awardM = tribalAwardM;
          needOnlyM = totalBudgetM * 0.02;
        } else {
          const sNeed = r.need_bn / totNeedCore;
          const sHealth = (r.hb_cws + 1.5 * r.sv_cws) / totHealthCore;
          const sPfas = r.pfas_pop / totPfasCore;
          const sLead = r.lead / totLeadCore;
          const sEq = (r.pop > 0 ? (r.need_bn * 1e9) / r.pop : 0) / totEquityCore;
          const share = w.need * sNeed + w.health * sHealth + w.pfas * sPfas + w.lead * sLead + w.equity * sEq;
          awardM = coreBudgetM * share;
          needOnlyM = totalBudgetM * 0.98 * sNeed;
        }
        const effBn = effBacklogBn(r, useReg);
        const annNeedM = (effBn * 1000.0) / 20.0;
        const covPct = annNeedM > 0 ? (awardM / annNeedM) * 100.0 : 0;
        const yrs = awardM > 0.01 ? (effBn * 1000.0) / awardM : 999;
        const perCap = r.pop > 0 ? (awardM * 1e6) / r.pop : 0;
        const mult = r.srf_base_m > 0.01 ? awardM / r.srf_base_m : 0;
        const formulaRatio = needOnlyM > 0.01 ? awardM / needOnlyM : 1;
        return { r, awardM, perCap, mult, covPct, yrs, effBn, formulaRatio };
      });

      const totEffBacklogBn = results.reduce((a, x) => a + x.effBn, 0);
      const totRawBacklogBn = natRows.reduce((a, r) => a + r.need_bn, 0);
      const savedBacklogBn = totRawBacklogBn - totEffBacklogBn;
      const natAnnNeedBn = totEffBacklogBn / 20.0;
      const natCovPct = natAnnNeedBn > 0 ? (budgetBn / natAnnNeedBn) * 100.0 : 0;
      const natYrs = budgetBn > 0 ? totEffBacklogBn / budgetBn : 999;
      const baseYrs = totBaseSrfM > 0 ? (totRawBacklogBn * 1000.0) / totBaseSrfM : 999;
      const tribalRes = results.find((x) => x.r.overlay);
      const topGainer = results.slice().sort((a, b) => b.formulaRatio - a.formulaRatio)[0];

      const kpisEl = document.getElementById("nt-alloc-kpis");
      if (kpisEl) {
        kpisEl.innerHTML = [
          {
            label: "Simulated Federal Budget",
            value: "$" + budgetBn.toFixed(1) + "B/yr",
            sub: natCovPct.toFixed(1) + "% of $" + natAnnNeedBn.toFixed(1) + "B/yr effective need (" + (totalBudgetM / totBaseSrfM).toFixed(1) + "x FY26 Base)",
          },
          {
            label: "Years to Clear National Need",
            value: (natYrs > 500 ? ">500" : natYrs.toFixed(0)) + " yrs",
            sub: (useReg ? "Regionalization trims $" + savedBacklogBn.toFixed(0) + "B · " : "") + "vs. " + Math.round(baseYrs) + " yrs at FY26 base SRF",
          },
          {
            label: "Tribal Nations Trust Award",
            value: tribalRes ? fmtDollarsM(tribalRes.awardM) + "/yr" : "—",
            sub: tribalRes ? "Clears $" + tribalRes.effBn.toFixed(2) + "B DWINSA need in " + tribalRes.yrs.toFixed(1) + " yrs (vs. 178 yrs at $22.9M)" : "",
          },
          {
            label: "Top Formula Gainer vs. Pure Need",
            value: topGainer ? topGainer.r.short + " " + topGainer.formulaRatio.toFixed(2) + "x" : "—",
            sub: topGainer ? topGainer.r.name + " (" + fmtDollarsM(topGainer.awardM) + "/yr · $" + Math.round(topGainer.perCap) + "/p)" : "",
          },
        ].map((k) =>
          '<div class="sb-kpi"><div class="sb-kpi-lbl">' + escHtml(k.label) + '</div><div class="sb-kpi-val mono">' + escHtml(k.value) + '</div><div class="sb-kpi-sub">' + escHtml(k.sub) + '</div></div>'
        ).join("");
      }

      const top12 = results.slice().sort((a, b) => b.awardM - a.awardM).slice(0, 12);
      const maxBar = Math.max(...top12.map((x) => Math.max(x.awardM, x.r.srf_base_m)), 1) * 1.05;
      const barsEl = document.getElementById("nt-alloc-bars");
      if (barsEl) {
        barsEl.innerHTML = top12.map((x) => {
          const wPct = Math.min(100, (x.awardM / maxBar) * 100);
          const bPct = Math.min(100, (x.r.srf_base_m / maxBar) * 100);
          const lbl = x.r.short + " · " + x.r.name.split(" (")[0];
          return '<div class="sb-bar-row"><span class="small"><strong>' + escHtml(lbl) + '</strong></span><div class="sb-bar-track"><div class="sb-bar-fill" style="width:' + wPct.toFixed(1) + '%;background:#0f4c81"></div><div class="sb-bar-mark" style="left:' + bPct.toFixed(1) + '%" title="FY26 Base SRF: ' + fmtDollarsM(x.r.srf_base_m) + '/yr"></div></div><span class="mono small" style="text-align:right">' + escHtml(fmtDollarsM(x.awardM) + "/yr") + '</span></div>';
        }).join("");
      }

      const q = (allocSearchEl ? allocSearchEl.value : "").trim().toLowerCase();
      const sorted = results
        .filter((x) => !q || x.r.name.toLowerCase().includes(q) || x.r.short.toLowerCase().includes(q))
        .sort((a, b) => {
          if (allocSort === "percap") return b.perCap - a.perCap;
          if (allocSort === "mult") return b.mult - a.mult;
          if (allocSort === "years") return a.yrs - b.yrs;
          return b.awardM - a.awardM;
        });

      lastAllocResults = sorted;
      const tbody = document.getElementById("nt-alloc-tbody");
      if (tbody) {
        tbody.innerHTML = sorted.map((x) => {
          const multCls = x.mult >= 2.0 ? "txt-pass" : x.mult < 1.0 ? "txt-fail" : "";
          const yrStr = x.yrs > 500 ? ">500 yr" : x.yrs.toFixed(1) + " yr";
          return '<tr><td><a class="state-link" href="' + escHtml(x.r.href) + '"><strong>' + escHtml(x.r.name) + '</strong></a> <span class="mono small muted">' + escHtml(x.r.short) + '</span></td>'
            + '<td class="num mono"><strong>' + escHtml(fmtDollarsM(x.awardM)) + '/yr</strong></td>'
            + '<td class="num mono">$' + Math.round(x.perCap).toLocaleString() + '</td>'
            + '<td class="num mono muted">' + escHtml(fmtDollarsM(x.r.srf_base_m)) + '</td>'
            + '<td class="num mono ' + multCls + '"><strong>' + x.mult.toFixed(1) + 'x</strong></td>'
            + '<td class="num mono">' + x.covPct.toFixed(0) + '%</td>'
            + '<td class="num mono">' + escHtml(yrStr) + '</td>'
            + '<td><a class="jump-chip" href="' + escHtml(x.r.href) + '#sandbox">Live WASM &rarr;</a></td></tr>';
        }).join("");
      }
    }

    [budgetEl, tribalEl, wNeedEl, wHealthEl, wPfasEl, wLeadEl, wEquityEl, regEffEl, allocSearchEl].forEach((el) => {
      if (el) el.addEventListener("input", renderAllocator);
    });
    document.querySelectorAll("[data-nt-preset]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const p = ALLOC_PRESETS[btn.dataset.ntPreset];
        if (!p) return;
        document.querySelectorAll("[data-nt-preset]").forEach((b) => b.classList.toggle("active", b === btn));
        budgetEl.value = String(p.budget);
        tribalEl.value = String(p.tribal);
        wNeedEl.value = String(p.need);
        wHealthEl.value = String(p.health);
        wPfasEl.value = String(p.pfas);
        wLeadEl.value = String(p.lead);
        wEquityEl.value = String(p.equity);
        if (regEffEl) regEffEl.checked = p.reg;
        renderAllocator();
      });
    });
    document.querySelectorAll("[data-nt-sort]").forEach((btn) => {
      btn.addEventListener("click", () => {
        allocSort = btn.dataset.ntSort;
        document.querySelectorAll("[data-nt-sort]").forEach((b) => b.classList.toggle("active", b === btn));
        renderAllocator();
      });
    });

    if (ntExportBtn) {
      ntExportBtn.addEventListener("click", () => {
        if (!lastAllocResults.length) return;
        const headers = [
          "jurisdiction",
          "short",
          "is_tribal_overlay",
          "population",
          "simulated_award_usd_m",
          "usd_per_resident_yr",
          "fy26_base_srf_usd_m",
          "shift_vs_base_x",
          "effective_20yr_backlog_usd_bn",
          "annual_need_covered_pct",
          "years_to_clear",
        ];
        const rows = lastAllocResults.map((x) => [
          x.r.name,
          x.r.short,
          x.r.overlay ? "yes" : "no",
          x.r.pop,
          x.awardM.toFixed(2),
          Math.round(x.perCap),
          x.r.srf_base_m.toFixed(2),
          x.mult.toFixed(2),
          x.effBn.toFixed(2),
          x.covPct.toFixed(1),
          x.yrs > 500 ? ">500" : x.yrs.toFixed(1),
        ]);
        downloadCsv("american-water-funding-allocation.csv", headers, rows);
      });
    }

    const ntAllocCopyBtn = document.getElementById("nt-alloc-copy-link");
    if (ntAllocCopyBtn) {
      ntAllocCopyBtn.addEventListener("click", () => {
        const h = "alloc=b=" + parseFloat(budgetEl.value || "15").toFixed(1)
          + "&t=" + parseFloat(tribalEl.value || "3.5").toFixed(1)
          + "&w=" + [wNeedEl, wHealthEl, wPfasEl, wLeadEl, wEquityEl].map((e) => Math.round(parseFloat((e && e.value) || "0"))).join(",")
          + "&reg=" + (regEffEl && regEffEl.checked ? "1" : "0");
        history.replaceState(null, "", "#" + h);
        copyTextWithFeedback(ntAllocCopyBtn, buildShareUrl(h));
      });
    }

    // ---- Part B: Head-to-Head Jurisdiction Comparator (2-4 of 53) ----
    const cmpSels = [0, 1, 2, 3].map((i) => document.getElementById("nt-cmp-" + i));
    const NT_CMP_SPEC = [
      { label: "Priority Triage Score (0–100)", dir: "low", val: (r) => (r.score >= 0 ? r.score : null), fmt: (r) => (r.score >= 0 ? r.score.toFixed(1) + " (#" + r.rank + ")" : "Federal Overlay") },
      { label: "Top Risk Driver", dir: "none", val: () => null, fmt: (r) => r.driver },
      { label: "Population (Census 2025 / IHS)", dir: "none", val: () => null, fmt: (r) => fmtPop(r.pop) },
      { label: "20-Yr EPA Backlog (DWINSA+CWNS)", dir: "low", val: (r) => r.need_bn, fmt: (r) => "$" + r.need_bn.toFixed(2) + "B ($" + (r.pop > 0 ? Math.round((r.need_bn * 1e9) / r.pop).toLocaleString() : "—") + "/p)" },
      { label: "FY26 EPA Federal SRF Base", dir: "high", val: (r) => (r.pop > 0 ? (r.srf_base_m * 1e6) / r.pop : null), fmt: (r) => fmtDollarsM(r.srf_base_m) + "/yr (+ " + fmtDollarsM(r.iija_m) + " expiring IIJA)" },
      { label: "Years to Clear @ FY26 Base SRF", dir: "low", val: (r) => (r.srf_base_m > 0 ? (r.need_bn * 1000) / r.srf_base_m : null), fmt: (r) => (r.srf_base_m > 0 ? Math.round((r.need_bn * 1000) / r.srf_base_m) + " yrs" : "—") },
      { label: "SDWIS CWS Health Violations", dir: "low", val: (r) => (r.hb_pct >= 0 ? r.hb_pct : null), fmt: (r) => (r.hb_pct >= 0 ? r.hb_pct.toFixed(1) + "% (" + r.hb_cws + " CWS · " + r.sv_cws + " SV)" : "—") },
      { label: "UCMR 5 PFAS > EPA MCL", dir: "low", val: (r) => (r.pfas_pct >= 0 ? r.pfas_pct : null), fmt: (r) => (r.pfas_pct >= 0 ? r.pfas_pct.toFixed(1) + "% (" + fmtPop(r.pfas_pop) + ")" : "—") },
      { label: "Lead Service Lines (per 1k)", dir: "low", val: (r) => (r.pop > 0 && r.lead > 0 ? (r.lead / r.pop) * 1000 : null), fmt: (r) => (r.lead > 0 ? fmtPop(r.lead) + " (" + ((r.lead / Math.max(r.pop, 1)) * 1000).toFixed(1) + "/1k)" : "Unmeasured") },
      { label: "Unregulated Private Wells", dir: "low", val: (r) => (r.pop > 0 && r.wells > 0 ? (r.wells / r.pop) * 100 : null), fmt: (r) => (r.wells > 0 ? ((r.wells / Math.max(r.pop, 1)) * 100).toFixed(1) + "% (" + fmtPop(r.wells) + ")" : "Unmeasured") },
      { label: "Home Water Use (vs. DK 97 L/d)", dir: "low", val: (r) => (r.home_l > 0 ? r.home_l : null), fmt: (r) => (r.home_l > 0 ? Math.round(r.home_l) + " L/person/day" : "Unmeasured") },
      { label: "CortenForge L4 Avoided Capex", dir: "high", val: (r) => r.l4_saved_m, fmt: (r) => "$" + r.l4_saved_m.toFixed(1) + "M saved (" + r.l4_models + " models · " + fmtPop(r.l4_pop) + ")" },
      { label: "Live Blueprint & WASM Sandbox", dir: "none", val: () => null, fmt: (r) => '<a class="jump-chip" href="' + escHtml(r.href) + '#blueprint">Blueprint</a> <a class="jump-chip" href="' + escHtml(r.href) + '#sandbox">Live WASM &rarr;</a>', html: true },
    ];
    function setMatchup(ids) {
      cmpSels.forEach((sel, idx) => {
        if (!sel) return;
        const target = ids[idx] || "";
        if (target && byId[target]) sel.value = target;
        else if (idx >= 2) sel.value = "";
      });
      renderCompare();
    }

    function renderCompare() {
      const picked = cmpSels.map((s) => (s ? byId[s.value] : null)).filter(Boolean);
      const thead = document.getElementById("nt-cmp-thead");
      const tbody = document.getElementById("nt-cmp-tbody");
      if (!thead || !tbody || picked.length === 0) return;

      thead.innerHTML = '<tr><th>Metric (Primary Federal &amp; L4 Data)</th>' + picked.map((r) =>
        '<th><a class="state-link" href="' + escHtml(r.href) + '"><strong>' + escHtml(r.name) + '</strong></a><div class="small muted">' + escHtml(r.climate) + ' · ' + (r.overlay ? 'Federal Overlay' : 'US #' + r.rank + '/52') + '</div></th>'
      ).join("") + '</tr>';

      tbody.innerHTML = NT_CMP_SPEC.map((row) => {
        const nums = picked.map((r) => row.val(r)).filter((v) => v !== null && Number.isFinite(v));
        const hasSpread = nums.length >= 2 && Math.max(...nums) > Math.min(...nums);
        const bestVal = hasSpread ? (row.dir === "low" ? Math.min(...nums) : row.dir === "high" ? Math.max(...nums) : null) : null;
        const worstVal = hasSpread ? (row.dir === "low" ? Math.max(...nums) : row.dir === "high" ? Math.min(...nums) : null) : null;
        return '<tr><td><strong>' + escHtml(row.label) + '</strong></td>' + picked.map((r) => {
          const v = row.val(r);
          let cls = "mono small";
          if (v !== null && bestVal !== null && Math.abs(v - bestVal) < 1e-9) cls += " nt-best";
          else if (v !== null && worstVal !== null && Math.abs(v - worstVal) < 1e-9) cls += " nt-worst";
          const content = row.html ? row.fmt(r) : escHtml(row.fmt(r));
          return '<td class="' + cls + '">' + content + '</td>';
        }).join("") + '</tr>';
      }).join("");
    }

    const ntCmpCopyBtn = document.getElementById("nt-cmp-copy-link");
    if (ntCmpCopyBtn) {
      ntCmpCopyBtn.addEventListener("click", () => {
        const ids = cmpSels.map((s) => (s ? s.value : "")).filter((id) => id && byId[id]);
        if (!ids.length) return;
        const h = "compare-states=" + ids.join(",");
        history.replaceState(null, "", "#" + h);
        copyTextWithFeedback(ntCmpCopyBtn, buildShareUrl(h));
      });
    }
    const ntCmpCsvBtn = document.getElementById("nt-cmp-export-csv");
    if (ntCmpCsvBtn) {
      ntCmpCsvBtn.addEventListener("click", () => {
        const picked = cmpSels.map((s) => (s ? byId[s.value] : null)).filter(Boolean);
        if (!picked.length) return;
        const headers = ["metric"].concat(picked.map((r) => r.name + " (" + r.short + ")"));
        const rows = NT_CMP_SPEC.filter((s) => !s.html).map((s) => [s.label].concat(picked.map((r) => s.fmt(r))));
        downloadCsv("american-water-state-comparison.csv", headers, rows);
      });
    }

    function showNtTab(target) {
      document.querySelectorAll("[data-nt-tab]").forEach((b) => {
        const on = b.dataset.ntTab === target;
        b.classList.toggle("active", on);
        b.setAttribute("aria-selected", on ? "true" : "false");
      });
      document.querySelectorAll("[data-nt-panel]").forEach((p) => {
        p.hidden = p.dataset.ntPanel !== target;
      });
    }

    function applyNatToolHash() {
      const raw = (location.hash || "").replace(/^#/, "");
      if (raw.startsWith("compare-states=")) {
        const ids = raw.slice("compare-states=".length).split(",").map((s) => s.trim()).filter((id) => byId[id]).slice(0, 4);
        if (ids.length > 0) {
          showHubTab("funding");
          setMatchup(ids);
          showNtTab("compare");
          natTool.scrollIntoView({ behavior: "smooth", block: "start" });
        }
      } else if (raw.startsWith("alloc=")) {
        const qs = new URLSearchParams(raw.slice("alloc=".length));
        const b = parseFloat(qs.get("b"));
        const t = parseFloat(qs.get("t"));
        if (Number.isFinite(b) && budgetEl) budgetEl.value = String(Math.max(1, Math.min(65, b)));
        if (Number.isFinite(t) && tribalEl) tribalEl.value = String(Math.max(1, Math.min(10, t)));
        const ws = (qs.get("w") || "").split(",").map((v) => parseFloat(v));
        [wNeedEl, wHealthEl, wPfasEl, wLeadEl, wEquityEl].forEach((el, idx) => {
          if (el && Number.isFinite(ws[idx])) el.value = String(Math.max(0, Math.min(100, ws[idx])));
        });
        if (regEffEl && qs.has("reg")) regEffEl.checked = qs.get("reg") !== "0";
        showHubTab("funding");
        renderAllocator();
        showNtTab("allocator");
        natTool.scrollIntoView({ behavior: "smooth", block: "start" });
      }
    }

    cmpSels.forEach((sel) => {
      if (sel) sel.addEventListener("change", renderCompare);
    });
    document.querySelectorAll("[data-nt-matchup]").forEach((btn) => {
      btn.addEventListener("click", () => {
        document.querySelectorAll("[data-nt-matchup]").forEach((b) => b.classList.toggle("active", b === btn));
        setMatchup((btn.dataset.ntMatchup || "").split(","));
      });
    });

    if (natRows.length > 0) {
      renderAllocator();
      setMatchup(["minnesota", "wisconsin", "michigan", "new_jersey"]);
      applyNatToolHash();
      window.addEventListener("hashchange", applyNatToolHash);
    }
  }

  // Shared lazy loader for 34,877-entry 5-digit ZIP -> County/Tribal FIPS index
  let zipsCache = null;
  let zipsPromise = null;
  function ensureZipsIndex(url) {
    if (zipsCache) return Promise.resolve(zipsCache);
    if (!zipsPromise) {
      zipsPromise = fetch(url || "zips_index.json")
        .then((r) => (r.ok ? r.json() : {}))
        .then((obj) => {
          zipsCache = obj || {};
          return zipsCache;
        })
        .catch(() => {
          zipsCache = {};
          return zipsCache;
        });
    }
    return zipsPromise;
  }

  // National All-3,221-County + 34,877-ZIP Search (site/index.html -> counties_index.json + zips_index.json)
  const ncsSection = document.getElementById("national-county-search");
  if (ncsSection) {
    let ncsData = null;
    let ncsReadyResolve = null;
    const ncsReadyPromise = new Promise((res) => { ncsReadyResolve = res; });
    let ncsByFips = {};
    let ncsLabelToFips = {};
    let ncsFilter = "all";
    let ncsSort = "risk";
    let ncsLimit = 25;
    let lastNcsMatches = [];
    let ncsCmpFips = ["27123", "27163", "27037", "27053"];
    const ncsSearchEl = document.getElementById("ncs-search");
    const ncsStatus = document.getElementById("ncs-status");
    const ncsTbody = document.getElementById("ncs-tbody");
    const ncsMore = document.getElementById("ncs-more");
    const ncsExportBtn = document.getElementById("ncs-export-csv");
    const ncsCmpInputs = [0, 1, 2, 3].map((i) => document.getElementById("ncs-cmp-" + i));
    const ncsCmpExportBtn = document.getElementById("ncs-cmp-export-csv");

    function showNcsTab(target) {
      document.querySelectorAll("[data-ncs-tab]").forEach((b) => {
        const on = b.dataset.ncsTab === target;
        b.classList.toggle("active", on);
        b.setAttribute("aria-selected", on ? "true" : "false");
      });
      document.querySelectorAll("[data-ncs-panel]").forEach((p) => {
        p.hidden = p.dataset.ncsPanel !== target;
      });
      if (target === "compare") renderNcsCompare();
    }

    document.querySelectorAll("[data-ncs-tab]").forEach((btn) => {
      btn.addEventListener("click", () => showNcsTab(btn.dataset.ncsTab));
    });

    function ncsCountyLabel(c) {
      return c.name + ", " + c.sh + " (" + c.fips + ")";
    }

    function resolveCountyInput(val) {
      const s = String(val || "").trim();
      if (!s) return "";
      if (ncsByFips[s]) return s;
      const m = s.match(/\((\d{5})\)\s*$/) || s.match(/\b(\d{5})\b/);
      if (m && ncsByFips[m[1]]) return m[1];
      const low = s.toLowerCase();
      if (ncsLabelToFips[low]) return ncsLabelToFips[low];
      if (ncsData) {
        const hit = ncsData.counties.find((c) => ncsCountyLabel(c).toLowerCase().includes(low));
        if (hit) return hit.fips;
      }
      return "";
    }

    const NCS_CMP_SPECS = [
      { label: "Jurisdiction & FIPS", dir: "none", val: () => null, fmt: (c) => (c.ov ? "Federal Tribal Overlay" : c.st.replace(/_/g, " ").replace(/\b\w/g, (m) => m.toUpperCase())) + " · FIPS " + c.fips },
      { label: "Population (Census 2024)", dir: "none", val: () => null, fmt: (c) => c.pop.toLocaleString() },
      { label: "Median Household Income & DAC", dir: "high", val: (c) => c.mhi, fmt: (c) => (c.mhi ? "$" + c.mhi.toLocaleString() : "—") + (c.pov !== null ? " · " + c.pov.toFixed(1) + "% pov" : "") + (c.dac ? " · DAC Eligible" : "") },
      { label: "Unregulated Private Wells (USGS)", dir: "low", val: (c) => (c.w !== null && c.pop > 0 ? (c.w / c.pop) * 100 : null), fmt: (c) => (c.w !== null ? c.w.toLocaleString() + " (" + (c.pop > 0 ? Math.min(100, (c.w / c.pop) * 100).toFixed(1) + "%" : "—") + ")" : "—") },
      { label: "Home Water Use (vs. DK 97 L/d)", dir: "low", val: (c) => c.hl, fmt: (c) => (c.hl !== null ? Math.round(c.hl) + " L/person/day" : "—") },
      { label: "Active Public Systems (Small <=3.3k)", dir: "low", val: (c) => c.sm, fmt: (c) => c.cws + " CWS (" + c.sm + " small)" },
      { label: "Physical Interconnects & Untreated GW", dir: "low", val: (c) => c.ut || 0, fmt: (c) => (c.wh || 0) + " hubs · " + (c.wb || 0) + " buyers · " + (c.ut || 0) + " untreated GW" },
      { label: "Inspector Significant Deficiencies", dir: "low", val: (c) => c.sd || 0, fmt: (c) => (c.sd || 0) + " CWS" + (Array.isArray(c.da) && c.da.length > 0 ? " (" + c.da.slice(0, 3).join(", ") + ")" : "") },
      { label: "3-Yr SDWIS Health Violations", dir: "low", val: (c) => c.vio, fmt: (c) => c.vio + " CWS" + (Array.isArray(c.vc) && c.vc.length > 0 ? " (" + c.vc.slice(0, 3).join(", ") + ")" : "") },
      { label: "Open Violations & MCL Peaks", dir: "low", val: (c) => c.ovio || 0, fmt: (c) => (c.ovio || 0) + " open" + (Array.isArray(c.mp) && c.mp.length > 0 ? " · " + c.mp.slice(0, 2).join("; ") : "") },
      { label: "Formal Enforcement Orders (2023+)", dir: "low", val: (c) => c.enf || 0, fmt: (c) => (c.enf || 0) + " CWS under EPA/State orders" },
      { label: "Tier-1 Acute 24-Hr Notices (2023+)", dir: "low", val: (c) => c.t1 || 0, fmt: (c) => (c.t1 || 0) + " CWS" },
      { label: "Peak LCR Lead 90th (vs. NL 5 ppb)", dir: "low", val: (c) => c.lead, fmt: (c) => (c.lead !== null ? c.lead.toFixed(1) + " ppb (" + c.l5 + " >5 ppb)" : "—") },
      { label: "EPA Known/Potential LSL Notices", dir: "low", val: (c) => c.lsl || 0, fmt: (c) => (c.lsl || 0) + " CWS reported PBSL/LALE" },
      { label: "Peak UCMR 5 Regulated PFAS", dir: "low", val: (c) => c.pfas, fmt: (c) => (c.pfas !== null ? c.pfas.toFixed(1) + " ppt " + (c.pn || "") + " (" + c.pex + " > MCL)" : "Non-detect / Untested") },
      { label: "UCMR 5 Short-Chain PFAS & Lithium", dir: "low", val: (c) => Math.max(c.up_ppt || 0, c.li || 0) || null, fmt: (c) => {
        const parts = [];
        if (c.up > 0 && c.up_ppt !== null) parts.push(c.up_ppt.toFixed(1) + " ppt " + (c.up_nm || "unreg") + " (" + c.up + " CWS)");
        if (c.li !== null) parts.push("Li " + c.li.toFixed(0) + " ppb (" + (c.li10 || 0) + " >=10)");
        return parts.length > 0 ? parts.join(" · ") : "—";
      } },
      { label: "County Dossier & Live 10-Check WASM", dir: "none", val: () => null, html: true, fmt: (c) => '<a class="jump-chip" href="' + escHtml(c.st + "/index.html#counties/" + c.fips) + '">Inspect &amp; Run WASM &rarr;</a>' },
    ];

    function syncCmpInputs() {
      ncsCmpInputs.forEach((inp, idx) => {
        if (!inp) return;
        const c = ncsByFips[ncsCmpFips[idx] || ""];
        inp.value = c ? ncsCountyLabel(c) : "";
      });
    }

    function renderNcsCompare() {
      const thead = document.getElementById("ncs-cmp-thead");
      const tbody = document.getElementById("ncs-cmp-tbody");
      const stEl = document.getElementById("ncs-cmp-status");
      if (!thead || !tbody || !ncsData) return;
      const picked = ncsCmpFips.map((f) => ncsByFips[f]).filter(Boolean);
      if (picked.length === 0) {
        thead.innerHTML = "";
        tbody.innerHTML = '<tr><td class="muted">Select 2 to 4 counties or Tribal regions above to compare side-by-side.</td></tr>';
        return;
      }
      if (stEl) {
        stEl.textContent = "Comparing " + picked.length + " jurisdictions: " + picked.map((c) => c.name + " (" + c.sh + ")").join(" vs. ");
      }
      thead.innerHTML = '<tr><th>Primary Federal Metric</th>' + picked.map((c) =>
        '<th><a class="state-link" href="' + escHtml(c.st + "/index.html#counties/" + c.fips) + '"><strong>' + escHtml(c.name) + '</strong></a><div class="small muted mono">' + escHtml(c.sh) + ' · FIPS ' + escHtml(c.fips) + (c.dac ? ' · DAC' : '') + '</div></th>'
      ).join("") + '</tr>';

      tbody.innerHTML = NCS_CMP_SPECS.map((row) => {
        const nums = picked.map((c) => row.val(c)).filter((v) => v !== null && v !== undefined && Number.isFinite(v));
        const hasSpread = nums.length >= 2 && Math.max(...nums) > Math.min(...nums);
        const bestVal = hasSpread ? (row.dir === "low" ? Math.min(...nums) : row.dir === "high" ? Math.max(...nums) : null) : null;
        const worstVal = hasSpread ? (row.dir === "low" ? Math.max(...nums) : row.dir === "high" ? Math.min(...nums) : null) : null;
        return '<tr><td><strong>' + escHtml(row.label) + '</strong></td>' + picked.map((c) => {
          const v = row.val(c);
          let cls = "mono small";
          if (v !== null && v !== undefined && bestVal !== null && Math.abs(v - bestVal) < 1e-9) cls += " nt-best";
          else if (v !== null && v !== undefined && worstVal !== null && Math.abs(v - worstVal) < 1e-9) cls += " nt-worst";
          const content = row.html ? row.fmt(c) : escHtml(row.fmt(c));
          return '<td class="' + cls + '">' + content + '</td>';
        }).join("") + '</tr>';
      }).join("");
    }

    function setNcsMatchup(fipsList) {
      ncsCmpFips = [0, 1, 2, 3].map((i) => (fipsList[i] && ncsByFips[fipsList[i]] ? fipsList[i] : ""));
      syncCmpInputs();
      renderNcsCompare();
    }

    function pinCountyToCompare(fips) {
      if (!ncsByFips[fips]) return;
      if (!ncsCmpFips.includes(fips)) {
        const emptyIdx = ncsCmpFips.findIndex((f) => !f);
        if (emptyIdx >= 0) ncsCmpFips[emptyIdx] = fips;
        else ncsCmpFips[3] = fips;
      }
      document.querySelectorAll("[data-ncs-matchup]").forEach((b) => b.classList.remove("active"));
      syncCmpInputs();
      showNcsTab("compare");
      const tbl = document.getElementById("ncs-cmp-table");
      if (tbl) tbl.scrollIntoView({ behavior: "smooth", block: "nearest" });
    }

    ncsCmpInputs.forEach((inp, idx) => {
      if (!inp) return;
      const onPick = () => {
        const val = inp.value.trim();
        if (!val) {
          ncsCmpFips[idx] = "";
          renderNcsCompare();
          return;
        }
        const f = resolveCountyInput(val);
        if (f) {
          ncsCmpFips[idx] = f;
          document.querySelectorAll("[data-ncs-matchup]").forEach((b) => b.classList.remove("active"));
          renderNcsCompare();
        }
      };
      inp.addEventListener("change", onPick);
      inp.addEventListener("input", () => {
        if (!inp.value.trim() || /\(\d{5}\)\s*$/.test(inp.value.trim()) || /^\d{5}$/.test(inp.value.trim())) onPick();
      });
    });

    document.querySelectorAll("[data-ncs-matchup]").forEach((btn) => {
      btn.addEventListener("click", () => {
        document.querySelectorAll("[data-ncs-matchup]").forEach((b) => b.classList.toggle("active", b === btn));
        setNcsMatchup((btn.dataset.ncsMatchup || "").split(","));
      });
    });

    const ncsCmpCopyBtn = document.getElementById("ncs-cmp-copy-link");
    if (ncsCmpCopyBtn) {
      ncsCmpCopyBtn.addEventListener("click", () => {
        const picked = ncsCmpFips.filter((f) => f && ncsByFips[f]);
        if (!picked.length) return;
        const h = "compare-counties=" + picked.join(",");
        history.replaceState(null, "", "#" + h);
        copyTextWithFeedback(ncsCmpCopyBtn, buildShareUrl(h));
      });
    }

    function applyNcsCompareHash() {
      const raw = (location.hash || "").replace(/^#/, "");
      if (raw.startsWith("compare-counties=") && ncsData) {
        const list = raw.slice("compare-counties=".length).split(",").map((s) => s.trim()).filter((f) => ncsByFips[f]).slice(0, 4);
        if (list.length > 0) {
          showHubTab("counties");
          setNcsMatchup(list);
          showNcsTab("compare");
          ncsSection.scrollIntoView({ behavior: "smooth", block: "start" });
        }
      }
    }

    if (ncsCmpExportBtn) {
      ncsCmpExportBtn.addEventListener("click", () => {
        const picked = ncsCmpFips.map((f) => ncsByFips[f]).filter(Boolean);
        if (!picked.length) return;
        const headers = ["metric"].concat(picked.map((c) => c.name + " (" + c.sh + " " + c.fips + ")"));
        const rows = NCS_CMP_SPECS.filter((s) => !s.html).map((s) => [s.label].concat(picked.map((c) => s.fmt(c))));
        downloadCsv("american-water-county-comparison.csv", headers, rows);
      });
    }

    function ncsRisk(c) {
      return (c.pex * 50) + (c.vio * 18) + (c.l5 * 14) + (Math.min(c.pfas || 0, 100) * 0.8) + (Math.min(c.lead || 0, 50) * 1.0) + (c.sm * 0.4);
    }

    function renderNcs() {
      if (!ncsData || !ncsTbody) return;
      const q = (ncsSearchEl ? ncsSearchEl.value : "").trim().toLowerCase();
      const isZip5 = /^\d{5}$/.test(q);
      if (isZip5 && !zipsCache) {
        if (ncsStatus) ncsStatus.textContent = "Looking up ZIP " + q + " across 34,877 U.S. ZIP codes…";
        ensureZipsIndex(ncsSection.dataset.zipsIndex || "zips_index.json").then(() => renderNcs());
        return;
      }
      const zipFipsList = isZip5 && zipsCache && zipsCache[q] ? zipsCache[q].split(",") : null;
      const tokens = q ? q.split(/\s+/).filter(Boolean) : [];
      const matches = ncsData.counties.filter((c) => {
        if (zipFipsList) {
          return zipFipsList.includes(c.fips);
        }
        if (ncsFilter === "pfas" && c.pex <= 0) return false;
        if (ncsFilter === "li10" && (!c.li10 || c.li10 <= 0)) return false;
        if (ncsFilter === "lead5" && c.l5 <= 0) return false;
        if (ncsFilter === "lsl" && (!c.lsl || c.lsl <= 0)) return false;
        if (ncsFilter === "vio" && c.vio <= 0) return false;
        if (ncsFilter === "open" && (!c.ovio || c.ovio <= 0)) return false;
        if (ncsFilter === "enf" && (!c.enf || c.enf <= 0)) return false;
        if (ncsFilter === "t1" && (!c.t1 || c.t1 <= 0)) return false;
        if (ncsFilter === "dac" && !c.dac) return false;
        if (ncsFilter === "sigdef" && (!c.sd || c.sd <= 0)) return false;
        if (ncsFilter === "untreated" && (!c.ut || c.ut <= 0)) return false;
        if (ncsFilter === "wells30" && (!c.w || !c.pop || (c.w / c.pop) < 0.30)) return false;
        if (ncsFilter === "frag" && c.sm < 15) return false;
        if (ncsFilter === "tribal" && !c.ov) return false;
        if (tokens.length > 0) {
          const vcStr = Array.isArray(c.vc) ? c.vc.join(" ") : "";
          const daStr = Array.isArray(c.da) ? c.da.join(" ") : "";
          const mpStr = Array.isArray(c.mp) ? c.mp.join(" ") : "";
          const hay = (c.name + " " + c.sh + " " + c.st.replace(/_/g, " ") + " " + c.fips + " " + vcStr + " " + daStr + " " + mpStr + (c.pn ? " " + c.pn : "") + (c.up_nm ? " " + c.up_nm : "") + (c.li10 > 0 ? " lithium" : "")).toLowerCase();
          for (let i = 0; i < tokens.length; i++) {
            if (!hay.includes(tokens[i])) return false;
          }
        }
        return true;
      }).sort((a, b) => {
        if (zipFipsList) {
          return zipFipsList.indexOf(a.fips) - zipFipsList.indexOf(b.fips);
        }
        if (ncsSort === "enf") return (b.enf || 0) - (a.enf || 0) || b.pop - a.pop;
        if (ncsSort === "open") return (b.ovio || 0) - (a.ovio || 0) || b.pop - a.pop;
        if (ncsSort === "mhi") {
          const ma = a.mhi || 1e9, mb = b.mhi || 1e9;
          return ma - mb || b.pop - a.pop;
        }
        if (ncsSort === "pfas") return (b.pfas || -1) - (a.pfas || -1) || b.pop - a.pop;
        if (ncsSort === "lithium") return (b.li || -1) - (a.li || -1) || b.pop - a.pop;
        if (ncsSort === "lead") return (b.lead || -1) - (a.lead || -1) || b.pop - a.pop;
        if (ncsSort === "lsl") return (b.lsl || 0) - (a.lsl || 0) || b.pop - a.pop;
        if (ncsSort === "vio") return b.vio - a.vio || b.pop - a.pop;
        if (ncsSort === "sigdef") return (b.sd || 0) - (a.sd || 0) || b.pop - a.pop;
        if (ncsSort === "wells") return (b.w || -1) - (a.w || -1) || b.pop - a.pop;
        if (ncsSort === "home") return (b.hl || -1) - (a.hl || -1) || b.pop - a.pop;
        if (ncsSort === "small") return b.sm - a.sm || b.pop - a.pop;
        if (ncsSort === "pop") return b.pop - a.pop;
        return ncsRisk(b) - ncsRisk(a) || b.pop - a.pop;
      });

      lastNcsMatches = matches;
      const shown = matches.slice(0, ncsLimit);
      if (ncsStatus) {
        if (zipFipsList) {
          const names = shown.map((c) => c.name + (c.ov ? " (Tribal Overlay)" : ", " + c.sh)).join(" + ");
          ncsStatus.innerHTML = '<strong>ZIP ' + escHtml(q) + ' &rarr; ' + escHtml(names) + '</strong> (Census 2020 ZCTA + EPA SDWIS) &mdash; click <strong>Inspect</strong> to see every public water utility, violation cause &amp; private-well share.';
        } else {
          const trbTxt = ncsData.total_tribal_regions ? " + " + ncsData.total_tribal_regions + " Tribal regions" : "";
          const wellTxt = ncsData.total_wells ? " · " + (ncsData.total_wells / 1e6).toFixed(1) + "M on private wells" : "";
          ncsStatus.textContent = "Showing " + shown.length.toLocaleString() + " of " + matches.length.toLocaleString() + " matches (" + ncsData.total_counties.toLocaleString() + " counties" + trbTxt + " · " + ncsData.total_cws.toLocaleString() + " active CWS" + wellTxt + ")";
        }
      }
      ncsTbody.innerHTML = shown.map((c) => {
        const href = c.st + "/index.html#counties/" + c.fips;
        const vcTxt = Array.isArray(c.vc) && c.vc.length > 0 ? '<div class="cell-sub">' + escHtml(c.vc.join(" · ")) + '</div>' : "";
        const mpTxt = Array.isArray(c.mp) && c.mp.length > 0 ? '<div class="cell-sub txt-fail">' + escHtml(c.mp.join(" · ")) + '</div>' : "";
        const sdTxt = c.sd > 0 ? '<div class="cell-sub txt-warn">' + c.sd + ' insp. def' + (Array.isArray(c.da) && c.da.length > 0 ? ': ' + escHtml(c.da.slice(0, 2).join(", ")) : '') + '</div>' : "";
        const openTag = c.ovio > 0 ? ' <span class="pill pill-fail mono">' + c.ovio + ' open</span>' : '';
        const enfTag = c.enf > 0 ? ' <span class="pill pill-fail mono">' + c.enf + ' enf</span>' : '';
        const t1Tag = c.t1 > 0 ? ' <span class="pill pill-fail mono">' + c.t1 + ' T1</span>' : '';
        const vioCell = ((c.vio > 0 || c.enf > 0 || c.t1 > 0) ? (c.vio > 0 ? '<span class="pill pill-warn mono">' + c.vio + ' CWS</span>' : '') + openTag + enfTag + t1Tag + mpTxt + vcTxt : '<span class="muted mono">0</span>') + sdTxt;
        const leadCls = c.lead !== null && c.lead > 10 ? "txt-fail" : c.lead !== null && c.lead > 5 ? "txt-warn" : "";
        const lslSub = c.lsl > 0 ? '<div class="cell-sub txt-warn">' + c.lsl + ' LSL notice</div>' : '';
        const leadCell = (c.lead !== null ? '<span class="' + leadCls + '"><strong>' + c.lead.toFixed(1) + ' ppb</strong></span>' : '<span class="muted">—</span>') + lslSub;
        const regPfas = c.pfas !== null ? '<span class="' + (c.pex > 0 ? "pill pill-fail mono" : "mono") + '">' + c.pfas.toFixed(1) + ' ppt ' + escHtml(c.pn || "") + '</span>' : '';
        const upSub = c.up > 0 && c.up_ppt !== null ? '<div class="cell-sub">' + c.up + ' unreg: ' + c.up_ppt.toFixed(1) + ' ' + escHtml(c.up_nm || '') + '</div>' : '';
        const liCls = c.li !== null && c.li >= 60 ? "txt-fail" : c.li !== null && c.li >= 10 ? "txt-warn" : "";
        const liSub = c.li !== null ? '<div class="cell-sub ' + liCls + '">Li ' + c.li.toFixed(0) + ' ppb' + (c.li10 > 0 ? ' (' + c.li10 + ' &ge;10)' : '') + '</div>' : '';
        const pfasCell = (regPfas || (!upSub && !liSub ? '<span class="muted">—</span>' : '')) + upSub + liSub;
        const wPct = (c.w !== null && c.pop > 0) ? Math.min(100, Math.round((c.w / c.pop) * 100)) : null;
        const wellSub = c.w !== null ? '<div class="cell-sub">' + (c.w >= 1000 ? Math.round(c.w / 1000).toLocaleString() + 'k' : c.w) + ' wells (' + wPct + '%)</div>' : '';
        const homeCell = c.hl !== null ? Math.round(c.hl) + ' L/d' : '<span class="muted">—</span>';
        const cwsSubParts = [];
        if (c.wh > 0) cwsSubParts.push(c.wh + " hub" + (c.wh === 1 ? "" : "s"));
        if (c.wb > 0) cwsSubParts.push(c.wb + " buy");
        if (c.ut > 0) cwsSubParts.push(c.ut + " raw");
        const cwsSub = cwsSubParts.length > 0 ? '<div class="cell-sub">' + escHtml(cwsSubParts.join(" · ")) + '</div>' : '';
        const dacTag = c.dac ? ' <span class="pill pill-warn mono">DAC</span>' : '';
        const mhiSub = c.mhi ? ' · $' + Math.round(c.mhi / 1000) + 'k MHI' + (c.pov !== null ? ' (' + c.pov.toFixed(0) + '% pov)' : '') : '';
        const subMeta = c.ov ? 'Federal Tribal Overlay · ' + c.sm + ' small CWS' : 'FIPS ' + escHtml(c.fips) + ' · ' + c.sm + ' small CWS' + mhiSub;
        return '<tr><td><a class="state-row-link" href="' + escHtml(href) + '"><span class="mono state-code-box">' + escHtml(c.sh) + '</span> <strong>' + escHtml(c.name) + '</strong></a>' + dacTag + '<div class="cell-sub mono">' + subMeta + '</div></td>'
          + '<td class="num mono">' + c.pop.toLocaleString() + wellSub + '</td>'
          + '<td class="num mono small">' + homeCell + '</td>'
          + '<td class="num mono">' + c.cws + cwsSub + '</td>'
          + '<td class="num">' + vioCell + '</td>'
          + '<td class="num mono">' + leadCell + '</td>'
          + '<td class="num">' + pfasCell + '</td>'
          + '<td><div class="filter-group" style="gap:0.25rem"><a class="jump-chip" href="' + escHtml(href) + '">Inspect &rarr;</a><button type="button" class="jump-chip no-print" data-ncs-pin="' + escHtml(c.fips) + '">+ Compare</button></div></td></tr>';
      }).join("");
      ncsTbody.querySelectorAll("[data-ncs-pin]").forEach((btn) => {
        btn.addEventListener("click", () => pinCountyToCompare(btn.dataset.ncsPin));
      });

      if (ncsMore) {
        if (matches.length > ncsLimit) {
          ncsMore.hidden = false;
          ncsMore.textContent = "Show " + Math.min(matches.length, ncsLimit + 50).toLocaleString() + " of " + matches.length.toLocaleString() + " matching counties";
        } else {
          ncsMore.hidden = true;
        }
      }
    }

    document.querySelectorAll("[data-ncs-filter]").forEach((btn) => {
      btn.addEventListener("click", () => {
        ncsFilter = btn.dataset.ncsFilter;
        ncsLimit = 25;
        document.querySelectorAll("[data-ncs-filter]").forEach((b) => b.classList.toggle("active", b === btn));
        renderNcs();
      });
    });
    const ncsSortSel = document.getElementById("ncs-sort-select");
    if (ncsSortSel) {
      ncsSortSel.addEventListener("change", () => {
        ncsSort = ncsSortSel.value || "risk";
        ncsLimit = 25;
        renderNcs();
      });
    }
    document.querySelectorAll("[data-ncs-sort]").forEach((btn) => {
      btn.addEventListener("click", () => {
        ncsSort = btn.dataset.ncsSort;
        ncsLimit = 25;
        document.querySelectorAll("[data-ncs-sort]").forEach((b) => b.classList.toggle("active", b === btn));
        renderNcs();
      });
    });
    if (ncsSearchEl) {
      ncsSearchEl.addEventListener("input", () => {
        ncsLimit = 25;
        renderNcs();
      });
    }
    if (ncsMore) {
      ncsMore.addEventListener("click", () => {
        ncsLimit += 50;
        renderNcs();
      });
    }
    if (ncsExportBtn) {
      ncsExportBtn.addEventListener("click", () => {
        if (!lastNcsMatches.length) return;
        const headers = [
          "fips",
          "name",
          "state_id",
          "state_short",
          "is_tribal_overlay",
          "population",
          "median_income_usd",
          "poverty_pct",
          "dac_eligible",
          "private_well_pop",
          "home_use_lpd",
          "active_cws",
          "small_cws",
          "wholesale_buyers",
          "wholesale_hubs",
          "untreated_gw_cws",
          "sig_def_cws",
          "top_def_areas",
          "health_vio_cws",
          "open_vio_cws",
          "top_vio_causes",
          "top_mcl_peaks",
          "max_lead_ppb",
          "lead_over_5ppb_cws",
          "max_pfas_ppt",
          "max_pfas_name",
          "pfas_exceed_cws",
          "unreg_pfas_cws",
          "max_unreg_pfas_ppt",
          "max_unreg_pfas_name",
          "max_lithium_ppb",
          "lithium_over_10ppb_cws",
          "lsl_notice_cws",
          "formal_enf_cws",
          "tier1_acute_cws",
        ];
        const rows = lastNcsMatches.map((c) => [
          c.fips,
          c.name,
          c.st,
          c.sh,
          c.ov ? "yes" : "no",
          c.pop,
          c.mhi !== null ? c.mhi : "",
          c.pov !== null ? c.pov : "",
          c.dac ? "yes" : "no",
          c.w !== null ? c.w : "",
          c.hl !== null ? c.hl : "",
          c.cws,
          c.sm,
          c.wb || 0,
          c.wh || 0,
          c.ut || 0,
          c.sd || 0,
          Array.isArray(c.da) ? c.da.join("; ") : "",
          c.vio,
          c.ovio || 0,
          Array.isArray(c.vc) ? c.vc.join("; ") : "",
          Array.isArray(c.mp) ? c.mp.join("; ") : "",
          c.lead !== null ? c.lead : "",
          c.l5,
          c.pfas !== null ? c.pfas : "",
          c.pn || "",
          c.pex,
          c.up || 0,
          c.up_ppt !== null ? c.up_ppt : "",
          c.up_nm || "",
          c.li !== null ? c.li : "",
          c.li10 || 0,
          c.lsl || 0,
          c.enf || 0,
          c.t1 || 0,
        ]);
        const tag = ncsFilter === "all" ? "all" : ncsFilter;
        downloadCsv("american-water-counties-" + slugifyName(tag) + ".csv", headers, rows);
      });
    }

    (async function loadNationalCountyIndex() {
      try {
        const src = ncsSection.dataset.countiesIndex || "counties_index.json";
        const resp = await fetch(src);
        if (!resp.ok) throw new Error("HTTP " + resp.status);
        ncsData = await resp.json();
        ncsByFips = {};
        ncsLabelToFips = {};
        const dl = document.getElementById("ncs-cmp-datalist");
        const frag = dl ? document.createDocumentFragment() : null;
        ncsData.counties.forEach((c) => {
          ncsByFips[c.fips] = c;
          const lbl = ncsCountyLabel(c);
          ncsLabelToFips[lbl.toLowerCase()] = c.fips;
          if (frag) {
            const opt = document.createElement("option");
            opt.value = lbl;
            frag.appendChild(opt);
          }
        });
        if (dl && frag) dl.appendChild(frag);
        if (ncsReadyResolve) ncsReadyResolve(ncsData);
        syncCmpInputs();
        renderNcsCompare();
        applyNcsCompareHash();
        window.addEventListener("hashchange", applyNcsCompareHash);
        renderNcs();
      } catch (err) {
        if (ncsReadyResolve) ncsReadyResolve(null);
        if (ncsStatus) {
          ncsStatus.textContent = "All-county index unavailable (" + err.message + "). Open via GitHub Pages or a local HTTP server in site/ (browsers block fetch() on file://).";
        }
      }
    })();

    // ---- Instant Robinhood/Yahoo-Finance-Style ZIP Water Quote Hero (#zip-hero) ----
    const zipHero = document.getElementById("zip-hero");
    const zipInput = document.getElementById("zip-hero-input");
    const zipGoBtn = document.getElementById("zip-hero-go");
    const zipStatus = document.getElementById("zip-hero-status");
    const zipSwitcher = document.getElementById("zip-hero-switcher");
    const zipQuote = document.getElementById("zip-quote-card");

    if (zipHero && zipInput && zipQuote) {
      let heroActiveZip = "";
      let heroActiveFips = "";

      function renderMeter(val, maxScale, barPos, barLbl, fillCls) {
        const pct = Math.max(0, Math.min(100, (val / Math.max(maxScale, 1e-6)) * 100));
        const markPct = Math.max(2, Math.min(96, (barPos / Math.max(maxScale, 1e-6)) * 100));
        return '<div class="zip-meter-wrap"><div class="zip-meter-track"><div class="zip-meter-fill ' + fillCls + '" style="width:' + pct.toFixed(1) + '%"></div><div class="zip-meter-mark" style="left:' + markPct.toFixed(1) + '%" title="' + escHtml(barLbl) + '"></div></div><div class="zip-meter-cap mono">' + escHtml(barLbl) + '</div></div>';
      }

      function renderZipQuoteCard(c, zipCode) {
        if (!c) return;
        heroActiveFips = c.fips;
        heroActiveZip = zipCode || "";

        const stTitle = c.ov ? "Indian Country (Federal Tribal Overlay)" : c.st.replace(/_/g, " ").replace(/\b\w/g, (m) => m.toUpperCase());
        const countyUrl = c.st + "/index.html#counties/" + c.fips;
        const bpUrl = c.st + "/index.html#blueprint";

        // Plain-English overall signal badge
        let badgeCls = "pill-pass";
        let badgeTxt = "MEETS U.S. & GLOBAL HEALTH BARS";
        if (c.t1 > 0 || c.enf > 0 || c.ovio > 0) {
          badgeCls = "pill-fail";
          badgeTxt = "ACTION NEEDED — ACTIVE VIOLATIONS OR ENFORCEMENT";
        } else if (c.pex > 0 || c.vio > 0 || (c.lead !== null && c.lead > 10)) {
          badgeCls = "pill-fail";
          badgeTxt = "ABOVE U.S. LEGAL PFAS, LEAD OR SAFETY LIMIT";
        } else if ((c.lead !== null && c.lead > 5) || (c.pfas !== null && c.pfas > 2) || (c.up > 0 && c.up_ppt >= 10) || (c.li10 > 0) || c.lsl > 0 || c.sd > 0) {
          badgeCls = "pill-warn";
          badgeTxt = "PASSES U.S. LAW, FAILS EUROPEAN HEALTH BARS";
        }

        // Tile 1: Forever Chemicals (PFAS) & Lithium
        const pfasVal = c.pfas !== null ? c.pfas.toFixed(1) + " ppt " + (c.pn || "PFAS") : (c.up > 0 && c.up_ppt !== null ? c.up_ppt.toFixed(1) + " ppt " + (c.up_nm || "Short-Chain") : "None detected");
        const pfasCls = c.pex > 0 ? "txt-fail" : ((c.pfas !== null && c.pfas > 2) || (c.up > 0 && c.up_ppt >= 10) || c.li10 > 0 ? "txt-warn" : "txt-pass");
        const pfasNotes = [];
        if (c.pfas !== null) {
          const is10 = c.pn === "PFHxS" || c.pn === "PFNA" || c.pn === "HFPO-DA";
          const epaLim = is10 ? 10 : 4;
          pfasNotes.push(c.pex > 0
            ? (c.pfas / epaLim).toFixed(1) + "× EPA's " + epaLim + " ppt legal limit (" + c.pex + " utility over MCL)"
            : (c.pfas > 2 ? "Under EPA's " + epaLim + " ppt limit, " + (c.pfas / 2).toFixed(1) + "× Denmark's 2 ppt health bar" : "Below both EPA & Denmark's 2 ppt bar"));
        } else {
          pfasNotes.push("No regulated PFAS above EPA reporting limits in latest UCMR 5 tests");
        }
        if (c.up > 0 && c.up_ppt !== null) {
          pfasNotes.push("Plus " + c.up_ppt.toFixed(1) + " ppt unregulated " + (c.up_nm || "short-chain PFAS") + " (" + c.up + " CWS)");
        }
        if (c.li !== null && c.li >= 10) {
          pfasNotes.push("Lithium " + c.li.toFixed(0) + " ppb (" + (c.li / 10).toFixed(1) + "× EPA 10 ppb health reference)");
        }
        const pfasMeterVal = c.pfas !== null ? c.pfas : 0;
        const pfasMeterMax = Math.max(20, pfasMeterVal * 1.15);
        const pfasMeter = renderMeter(pfasMeterVal, pfasMeterMax, 4.0, "EPA 4 ppt PFOA/PFOS limit (Denmark: 2 ppt)", c.pex > 0 ? "fill-fail" : (pfasMeterVal > 2 ? "fill-warn" : "fill-pass"));

        // Tile 2: Lead & Old Pipes
        const leadVal = c.lead !== null ? c.lead.toFixed(1) + " ppb" : "No recent test";
        const leadCls = c.lead !== null && c.lead > 10 ? "txt-fail" : ((c.lead !== null && c.lead > 5) || c.lsl > 0 ? "txt-warn" : "txt-pass");
        const leadNotes = [];
        if (c.lead !== null) {
          if (c.lead > 15) leadNotes.push("Above EPA's 15 ppb Action Level (" + c.l5 + " utilities > 5 ppb)");
          else if (c.lead > 10) leadNotes.push("Passes today's 15 ppb rule, fails EPA's 2027 10 ppb rule & Dutch 5 ppb bar");
          else if (c.lead > 5) leadNotes.push("Legal in the U.S., but exceeds the Netherlands' 5 ppb limit (" + c.l5 + " utilities > 5 ppb)");
          else leadNotes.push("Peak utility 90th-percentile tap lead sits under the Dutch 5 ppb bar");
        }
        if (c.lsl > 0) leadNotes.push(c.lsl + " utility/utilities formally warned customers of known or potential lead pipes");
        const leadMeterVal = c.lead !== null ? c.lead : 0;
        const leadMeter = renderMeter(leadMeterVal, Math.max(20, leadMeterVal * 1.15), 5.0, "Dutch 5 ppb bar (U.S. EPA Action Level: 15 ppb)", leadMeterVal > 10 ? "fill-fail" : (leadMeterVal > 5 ? "fill-warn" : "fill-pass"));

        // Tile 3: Safety & Enforcement Record (Last 3 Yrs)
        const vioVal = c.vio === 0 && c.enf === 0 && c.t1 === 0 ? "0 health violations" : (c.vio + " " + (c.vio === 1 ? "utility" : "utilities") + " w/ violations");
        const vioCls = (c.ovio > 0 || c.enf > 0 || c.t1 > 0) ? "txt-fail" : (c.vio > 0 || c.sd > 0 ? "txt-warn" : "txt-pass");
        const vioNotes = [];
        if (c.ovio > 0) vioNotes.push(c.ovio + " still unresolved/open right now");
        if (c.enf > 0) vioNotes.push(c.enf + " under formal EPA/state enforcement orders");
        if (c.t1 > 0) vioNotes.push(c.t1 + " issued urgent 24-hr Tier-1 acute notices");
        if (Array.isArray(c.vc) && c.vc.length > 0) vioNotes.push("Top issues: " + c.vc.slice(0, 3).join(", "));
        if (c.sd > 0) vioNotes.push(c.sd + " flagged for physical defects in latest state inspection");
        if (vioNotes.length === 0) vioNotes.push("Clean 3-year EPA health-violation and formal enforcement record across all " + c.cws + " systems");

        // Tile 4: Private Wells, Water Use & Grant Eligibility
        const wellPct = (c.w !== null && c.pop > 0) ? Math.min(100, (c.w / c.pop) * 100) : null;
        const wellVal = wellPct !== null ? Math.round(wellPct) + "% private wells" : (c.mhi ? "$" + Math.round(c.mhi / 1000) + "k median income" : c.cws + " public systems");
        const wellCls = (wellPct !== null && wellPct >= 30) || c.dac ? "txt-warn" : "";
        const wellNotes = [];
        if (c.w !== null) wellNotes.push(c.w.toLocaleString() + " residents rely on private wells exempt from federal EPA testing");
        if (c.hl !== null) wellNotes.push("Home water use averages " + Math.round(c.hl) + " L/person/day (" + (c.hl / 97).toFixed(1) + "× Denmark's 97 L/day)");
        if (c.mhi !== null) wellNotes.push("Median household income $" + c.mhi.toLocaleString() + (c.dac ? " — Disadvantaged Community (qualifies for federal grant forgiveness)" : ""));

        // Plain-English 2-sentence takeaway ("What this means & what fixes it")
        const takes = [];
        if (c.ovio > 0 || c.enf > 0 || c.t1 > 0) {
          takes.push("At least one local utility has unresolved safety violations or active state/EPA enforcement—open the utility list below to see the exact system and contaminant peak.");
        } else if (c.pex > 0) {
          takes.push("Local tap water tested above EPA's 2024 forever-chemical (PFAS) limits; activated carbon or ion-exchange filters remove this reliably, and pooling plants with neighboring towns typically cuts upgrade costs ~25–30%.");
        } else if (c.lead !== null && c.lead > 5) {
          takes.push("Tap lead passes today's federal rule on paper but exceeds the Netherlands' 5 ppb health standard—accelerated block lead-pipe replacement plus corrosion control closes the gap.");
        } else if (c.li !== null && c.li >= 10) {
          takes.push("Elevated natural Lithium (" + c.li.toFixed(0) + " ppb) was detected under EPA UCMR 5; standard carbon filters do not remove Lithium, so reverse osmosis or selective ion exchange is required.");
        } else if (c.up > 0 && c.up_ppt >= 10) {
          takes.push("Regulated PFAS are low, but unregulated short-chain PFAS (" + c.up_ppt.toFixed(1) + " ppt " + (c.up_nm || "") + ") were detected—short-chain compounds break through standard carbon quickly and require dedicated ion-exchange polishing.");
        } else {
          takes.push("Public water utilities here meet current federal and global headline bars; the main focus is maintaining pipes, testing private wells, and preventing small-system operator turnover.");
        }
        if (c.sm >= 10) {
          takes.push("With " + c.sm + " small utilities (<=3,300 people) sharing this county, regionalizing or tying into nearby wholesale hubs (" + (c.wh || 0) + " existing hubs) is the fastest way to keep household bills affordable.");
        } else if (wellPct !== null && wellPct >= 25) {
          takes.push("Because " + Math.round(wellPct) + "% of residents drink from untested private wells, free county lab testing and under-sink filter vouchers matter just as much as municipal plant upgrades.");
        } else if (c.dac) {
          takes.push("Because county median income qualifies as a DWSRF Disadvantaged Community, upgrades here should target 50%–100% federal/state principal-forgiveness grants rather than ratepayer loans.");
        }

        const zipPill = zipCode ? '<span class="pill pill-group mono">ZIP ' + escHtml(zipCode) + '</span> ' : '';
        zipQuote.innerHTML =
          '<div class="zip-quote-top">'
            + '<div>'
              + '<div class="zip-quote-kicker">' + zipPill + '<span class="small muted">' + escHtml(stTitle) + ' &middot; FIPS ' + escHtml(c.fips) + '</span></div>'
              + '<h2 class="zip-quote-name">' + escHtml(c.name) + '</h2>'
              + '<div class="small muted">' + c.pop.toLocaleString() + ' residents &middot; ' + c.cws + ' active public water ' + (c.cws === 1 ? 'utility' : 'utilities') + ' (' + c.sm + ' small)</div>'
            + '</div>'
            + '<span class="pill ' + badgeCls + ' mono zip-verdict-pill">' + escHtml(badgeTxt) + '</span>'
          + '</div>'
          + '<div class="zip-vitals-grid">'
            + '<article class="zip-vital"><div class="zip-vital-lbl">Forever Chemicals (PFAS) &amp; Lithium</div><div class="zip-vital-val mono ' + pfasCls + '">' + escHtml(pfasVal) + '</div>' + pfasMeter + '<p class="zip-vital-sub">' + escHtml(pfasNotes.join(" · ")) + '</p></article>'
            + '<article class="zip-vital"><div class="zip-vital-lbl">Lead &amp; Service Pipes</div><div class="zip-vital-val mono ' + leadCls + '">' + escHtml(leadVal) + '</div>' + leadMeter + '<p class="zip-vital-sub">' + escHtml(leadNotes.join(" · ")) + '</p></article>'
            + '<article class="zip-vital"><div class="zip-vital-lbl">3-Year Safety &amp; Enforcement</div><div class="zip-vital-val mono ' + vioCls + '">' + escHtml(vioVal) + '</div><p class="zip-vital-sub">' + escHtml(vioNotes.join(" · ")) + '</p></article>'
            + '<article class="zip-vital"><div class="zip-vital-lbl">Private Wells, Use &amp; Affordability</div><div class="zip-vital-val mono ' + wellCls + '">' + escHtml(wellVal) + '</div><p class="zip-vital-sub">' + escHtml(wellNotes.join(" · ")) + '</p></article>'
          + '</div>'
          + '<div class="zip-takeaway"><strong>Plain-English Takeaway:</strong> ' + escHtml(takes.join(" ")) + '</div>'
          + '<div class="zip-quote-actions no-print">'
            + '<a class="zip-hero-btn" href="' + escHtml(countyUrl) + '">See Every Utility &amp; Live Fix Simulator &rarr;</a>'
            + '<button type="button" class="chip" id="zip-cmp-neighbors">Compare vs. Neighbors in ' + escHtml(c.sh) + '</button>'
            + '<a class="chip" href="' + escHtml(bpUrl) + '" style="text-decoration:none">Open ' + escHtml(c.sh) + ' 10-Yr Blueprint &rarr;</a>'
            + '<button type="button" class="chip" id="zip-copy-link">Copy Share Link</button>'
          + '</div>';
        zipQuote.hidden = false;

        const nbrBtn = document.getElementById("zip-cmp-neighbors");
        if (nbrBtn) {
          nbrBtn.addEventListener("click", () => {
            const peers = ncsData.counties
              .filter((x) => x.st === c.st && x.fips !== c.fips)
              .sort((a, b) => b.pop - a.pop)
              .slice(0, 3)
              .map((x) => x.fips);
            showHubTab("counties");
            setNcsMatchup([c.fips].concat(peers));
            showNcsTab("compare");
            ncsSection.scrollIntoView({ behavior: "smooth", block: "start" });
          });
        }
        const shareBtn = document.getElementById("zip-copy-link");
        if (shareBtn) {
          shareBtn.addEventListener("click", () => {
            const h = heroActiveZip ? ("zip=" + heroActiveZip) : ("county=" + heroActiveFips);
            history.replaceState(null, "", "#" + h);
            copyTextWithFeedback(shareBtn, buildShareUrl(h));
          });
        }
      }

      async function lookupHeroQuery(rawQuery, pushHash) {
        const q = String(rawQuery || "").trim();
        if (!q) return;
        if (zipStatus) {
          zipStatus.hidden = false;
          zipStatus.textContent = "Looking up " + q + "…";
        }
        const idx = await ncsReadyPromise;
        if (!idx) {
          if (zipStatus) zipStatus.textContent = "County data unavailable on file:// — open via GitHub Pages or a local HTTP server.";
          return;
        }
        const isZip5 = /^\d{5}$/.test(q);
        if (isZip5) {
          const zips = await ensureZipsIndex(ncsSection.dataset.zipsIndex || "zips_index.json");
          const rawFips = zips && zips[q] ? zips[q].split(",").filter((f) => ncsByFips[f]) : [];
          if (!rawFips.length) {
            if (zipStatus) zipStatus.textContent = "ZIP " + q + " not found in Census 2020 ZCTAs (try a nearby residential ZIP or county name).";
            zipQuote.hidden = true;
            if (zipSwitcher) zipSwitcher.hidden = true;
            return;
          }
          if (zipStatus) zipStatus.hidden = true;
          if (pushHash) history.replaceState(null, "", "#zip=" + q);
          if (zipSwitcher) {
            if (rawFips.length > 1) {
              zipSwitcher.hidden = false;
              zipSwitcher.innerHTML = '<span class="small muted">ZIP ' + escHtml(q) + ' spans ' + rawFips.length + ' jurisdictions:</span>'
                + rawFips.map((f, i) => '<button type="button" class="chip' + (i === 0 ? ' active' : '') + '" data-zip-pick="' + escHtml(f) + '">' + escHtml(ncsByFips[f].name) + ' (' + escHtml(ncsByFips[f].sh) + ')</button>').join("");
              zipSwitcher.querySelectorAll("[data-zip-pick]").forEach((btn) => {
                btn.addEventListener("click", () => {
                  zipSwitcher.querySelectorAll("[data-zip-pick]").forEach((b) => b.classList.toggle("active", b === btn));
                  renderZipQuoteCard(ncsByFips[btn.dataset.zipPick], q);
                });
              });
            } else {
              zipSwitcher.hidden = true;
            }
          }
          renderZipQuoteCard(ncsByFips[rawFips[0]], q);
          return;
        }

        const fips = resolveCountyInput(q);
        if (!fips || !ncsByFips[fips]) {
          if (zipStatus) zipStatus.textContent = "No county matched '" + q + "'. Type a 5-digit ZIP (like 55101) or pick a county from the list.";
          zipQuote.hidden = true;
          if (zipSwitcher) zipSwitcher.hidden = true;
          return;
        }
        if (zipStatus) zipStatus.hidden = true;
        if (zipSwitcher) zipSwitcher.hidden = true;
        if (pushHash) history.replaceState(null, "", "#county=" + fips);
        renderZipQuoteCard(ncsByFips[fips], "");
      }

      if (zipGoBtn) zipGoBtn.addEventListener("click", () => lookupHeroQuery(zipInput.value, true));
      zipInput.addEventListener("keydown", (e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          lookupHeroQuery(zipInput.value, true);
        }
      });
      zipInput.addEventListener("input", () => {
        const v = zipInput.value.trim();
        if (/^\d{5}$/.test(v) || /\(\d{5}\)\s*$/.test(v)) lookupHeroQuery(v, true);
      });
      document.querySelectorAll("[data-zip-try]").forEach((btn) => {
        btn.addEventListener("click", () => {
          zipInput.value = btn.dataset.zipTry;
          lookupHeroQuery(btn.dataset.zipTry, true);
        });
      });

      function applyHeroHash() {
        const raw = (location.hash || "").replace(/^#/, "");
        if (raw.startsWith("zip=")) {
          const z = raw.slice(4).trim();
          if (/^\d{5}$/.test(z)) {
            zipInput.value = z;
            lookupHeroQuery(z, false);
          }
        } else if (raw.startsWith("county=")) {
          const f = raw.slice(7).trim();
          if (/^\d{5}$/.test(f)) {
            zipInput.value = f;
            lookupHeroQuery(f, false);
          }
        }
      }
      applyHeroHash();
      window.addEventListener("hashchange", applyHeroHash);
    }
  }

  // All-County & Active Utility Explorer (#view-counties)
  const ctySection = document.getElementById("view-counties");
  if (ctySection) {
    let ctyLoaded = false;
    let ctyData = null;
    let ctyFilter = "all";
    let ctySort = "risk";
    let activeFips = "";
    let pendingFips = ((location.hash || "").match(/^#counties\/(\d{5})/) || [])[1] || "";
    const ctySearchEl = document.getElementById("cty-search");
    const ctyUtilFilterEl = document.getElementById("cty-util-filter");
    const ctySortSel = document.getElementById("cty-sort-select");
    const sConsol = document.getElementById("cty-s-consol");
    const sEbct = document.getElementById("cty-s-ebct");
    const sLslr = document.getElementById("cty-s-lslr");
    const sWell = document.getElementById("cty-s-well");
    const sGrant = document.getElementById("cty-s-grant");

    function encodeVioMask(causes) {
      if (!Array.isArray(causes)) return 0;
      let m = 0;
      causes.forEach((raw) => {
        const s = String(raw).toLowerCase();
        if (s.includes("arsenic")) m |= 1;
        if (s.includes("nitrate")) m |= 2;
        if (s.includes("tthm") || s.includes("haa5") || s.includes("dbp")) m |= 4;
        if (s.includes("radium") || s.includes("uranium") || s.includes("alpha") || s.includes("rad")) m |= 8;
        if (s.includes("swtr") || s.includes("coliform") || s.includes("gw rule") || s.includes("disinfectant")) m |= 16;
        if (s.includes("lcr")) m |= 32;
      });
      return m;
    }

    function ctyRiskScore(c) {
      return (c.pfas_ex * 50) + (c.vio_cws * 18) + (c.lead_gt5 * 14) + (Math.min(c.pfas || 0, 100) * 0.8) + (Math.min(c.lead || 0, 50) * 1.0) + (c.small_cws * 0.4);
    }

    function runCountyWasm() {
      if (!ctyData || !activeFips) return;
      const c = ctyData.counties.find((x) => x.fips === activeFips);
      if (!c) return;
      const consol = parseFloat(sConsol.value || "85");
      const ebct = parseFloat(sEbct.value || "15");
      const lslr = parseFloat(sLslr.value || "10");
      const wellPct = sWell ? parseFloat(sWell.value || "80") : 80;
      const grant = parseFloat(sGrant.value || "55");
      const setT = (id, v) => { const e = document.getElementById(id); if (e) e.textContent = v; };
      setT("cty-v-consol", consol.toFixed(0) + "%");
      setT("cty-v-ebct", ebct.toFixed(1) + " min");
      setT("cty-v-lslr", lslr.toFixed(0) + " yr");
      setT("cty-v-well", wellPct.toFixed(0) + "%");
      setT("cty-v-grant", grant.toFixed(0) + "%");

      if (!wasmExports) return;
      let len = 0;
      const vioMask = encodeVioMask(c.vio_causes);
      const scrPop = (!String(c.fips || "").startsWith("99") && c.pop > 0 && c.cws_pop > c.pop * 1.15)
        ? c.pop
        : (c.cws_pop || c.pop);
      if (typeof wasmExports.eval_county_screening_v3 === "function") {
        len = wasmExports.eval_county_screening_v3(
          scrPop,
          c.cws || 1,
          c.small_cws || 0,
          c.vio_cws || 0,
          c.lead || 0,
          c.pfas || 0,
          c.wells || 0,
          c.home_l || 0,
          c.mhi || 0,
          vioMask,
          c.ut || 0,
          c.sd || 0,
          c.wh || 0,
          c.wb || 0,
          c.lsl || 0,
          Math.max(c.ovio_cws || 0, c.enf || 0, c.t1 || 0),
          c.up_ppt || 0,
          c.li || 0,
          consol,
          ebct,
          lslr,
          wellPct,
          grant
        );
      } else if (typeof wasmExports.eval_county_screening_v2 === "function") {
        len = wasmExports.eval_county_screening_v2(
          scrPop,
          c.cws || 1,
          c.small_cws || 0,
          c.vio_cws || 0,
          c.lead || 0,
          c.pfas || 0,
          c.wells || 0,
          c.home_l || 0,
          c.mhi || 0,
          vioMask,
          consol,
          ebct,
          lslr,
          wellPct,
          grant
        );
      } else if (typeof wasmExports.eval_county_screening === "function") {
        len = wasmExports.eval_county_screening(
          scrPop,
          c.cws || 1,
          c.small_cws || 0,
          c.vio_cws || 0,
          c.lead || 0,
          c.pfas || 0,
          consol,
          ebct,
          lslr,
          grant
        );
      } else {
        return;
      }
      const data = readWasmJson(len);
      const verdict = document.getElementById("cty-wasm-verdict");
      if (verdict) {
        verdict.className = "pill mono " + (data.passed ? "pill-pass" : "pill-fail");
        verdict.textContent = (data.passed ? "PASS " : "FAIL ") + data.passed_count + "/" + data.total_checks;
      }
      renderScoreGauge(document.getElementById("cty-gauge-strip"), data, "cty-checks-drawer");
      const kpisEl = document.getElementById("cty-wasm-kpis");
      if (kpisEl) {
        kpisEl.innerHTML = data.kpis.map((k) =>
          '<div class="sb-kpi"><div class="sb-kpi-lbl">' + escHtml(k.label) + '</div><div class="sb-kpi-val mono">' + escHtml(k.value) + '</div><div class="sb-kpi-sub">' + escHtml(k.sub) + '</div></div>'
        ).join("");
      }
      const tbody = document.getElementById("cty-wasm-checks");
      if (tbody) {
        tbody.innerHTML = data.checks.map((ck) => {
          const kind = ck.holdout ? '<span class="pill pill-warn mono">HOLDOUT</span>' : '<span class="pill pill-group mono">CODE</span>';
          const res = ck.passed ? '<span class="pill pill-pass mono">PASS</span>' : '<span class="pill pill-fail mono">FAIL</span>';
          return '<tr class="' + (ck.passed ? "" : "sb-row-fail") + '"><td>' + kind + '</td><td><strong>' + escHtml(ck.name) + '</strong><div class="small muted">' + escHtml(ck.note) + '</div></td><td class="num mono">' + ck.actual.toFixed(2) + ' ' + escHtml(ck.unit) + '</td><td class="num mono">' + escHtml(ck.op) + ' ' + ck.threshold.toFixed(2) + ' ' + escHtml(ck.unit) + '</td><td>' + res + '</td></tr>';
        }).join("");
      }
    }

    function selectCounty(fips, pushHash) {
      if (!ctyData) return;
      const c = ctyData.counties.find((x) => x.fips === fips);
      if (!c) return;
      activeFips = fips;
      if (pushHash) {
        history.replaceState(null, "", "#counties/" + fips);
      }
      document.querySelectorAll("[data-cty-row]").forEach((tr) => {
        const on = tr.dataset.ctyRow === fips;
        tr.classList.toggle("active", on);
        if (on && pushHash === false) {
          tr.scrollIntoView({ behavior: "smooth", block: "nearest" });
        }
      });
      const nameEl = document.getElementById("cty-sel-name");
      const metaEl = document.getElementById("cty-sel-meta");
      const kpisEl = document.getElementById("cty-sel-kpis");
      const uTitle = document.getElementById("cty-utils-title");
      const uBody = document.getElementById("cty-utils-tbody");
      if (nameEl) nameEl.textContent = c.name + " (FIPS " + c.fips + ")";
      if (metaEl) metaEl.textContent = "Census 2024 pop " + c.pop.toLocaleString() + " · " + c.cws + " active CWS (" + c.small_cws + " small <=3,300 pop; " + c.gw + " groundwater, " + c.sw + " surface water) serving " + c.cws_pop.toLocaleString() + " residents";
      if (kpisEl) {
        const causesSub = Array.isArray(c.vio_causes) && c.vio_causes.length > 0 ? " · " + c.vio_causes.join(", ") : "";
        const peakSub = Array.isArray(c.mcl_peaks) && c.mcl_peaks.length > 0 ? " · Peak: " + c.mcl_peaks.join("; ") : "";
        const defSub = Array.isArray(c.da) && c.da.length > 0 ? "Latest survey: " + c.da.join(", ") : "Latest EPA/state sanitary survey (>=2021)";
        const cards = [
          { label: "Active Public Systems", value: c.cws + " CWS", sub: c.small_cws + " small (<=3,300) · " + (c.wh || 0) + " hubs · " + (c.wb || 0) + " buyers · " + (c.ut || 0) + " raw" },
          { label: "3-Yr SDWIS Health Vio", value: c.vio_cws + " CWS" + (c.ovio_cws > 0 ? " (" + c.ovio_cws + " open)" : ""), sub: c.vio_tot + " violations (" + c.sv_cws + " SV)" + (c.enf > 0 ? " · " + c.enf + " formal enf" : "") + (c.t1 > 0 ? " · " + c.t1 + " Tier-1 acute" : "") + causesSub + peakSub },
          { label: "Inspector Significant Def.", value: (c.sd || 0) + " CWS", sub: defSub },
          { label: "Peak LCR Lead 90th", value: c.lead !== null ? c.lead.toFixed(1) + " ppb" : "—", sub: c.lead_gt5 + " > Dutch 5.0 ppb" + (c.lsl > 0 ? " · " + c.lsl + " w/ EPA LSL notice" : "") },
          { label: "Peak UCMR 5 PFAS", value: c.pfas !== null ? c.pfas.toFixed(1) + " ppt" : "Non-detect / Untested", sub: (c.pfas_name ? c.pfas_name + " (" + c.pfas_ex + "/" + c.pfas_test + " > MCL)" : c.pfas_test + " tested") + (c.up_cws > 0 ? " · " + c.up_cws + " w/ unreg PFAS" : "") + (c.li !== null ? " · Li " + c.li.toFixed(0) + " ppb" : "") },
        ];
        if (c.wells !== null || c.home_l !== null) {
          const wpct = (c.wells !== null && c.pop > 0) ? Math.min(100, (c.wells / c.pop) * 100).toFixed(0) + "% untested" : "USGS 2015";
          const wVal = c.wells !== null ? c.wells.toLocaleString() + " ppl" : "—";
          const hVal = c.home_l !== null ? Math.round(c.home_l) + " L/person/day" : "—";
          cards.push({ label: "Private Wells & Home Use", value: wVal, sub: wpct + " · " + hVal + " (vs. DK 97 L/d)" });
        }
        if (c.mhi !== null) {
          const povStr = c.pov !== null ? c.pov.toFixed(1) + "% poverty" : "";
          const dacStr = c.dac ? "DWSRF DAC eligible (principal forgiveness)" : "Above 80% state MHI";
          cards.push({ label: "Median Income & DAC", value: "$" + c.mhi.toLocaleString(), sub: (povStr ? povStr + " · " : "") + dacStr });
        }
        kpisEl.innerHTML = cards.map((k) =>
          '<div class="sb-kpi"><div class="sb-kpi-lbl">' + escHtml(k.label) + '</div><div class="sb-kpi-val mono">' + escHtml(k.value) + '</div><div class="sb-kpi-sub">' + escHtml(k.sub) + '</div></div>'
        ).join("");
      }
      const allUtils = ctyData.utilities.filter((u) => u.fips === fips);
      if (ctyUtilFilterEl && pushHash !== "util-filter") ctyUtilFilterEl.value = "";
      const uq = (ctyUtilFilterEl ? ctyUtilFilterEl.value : "").trim().toLowerCase();
      const utils = uq
        ? allUtils.filter((u) => {
            const hay = (u.name + " " + u.pwsid + " " + (u.seller || "") + " " + (Array.isArray(u.vio_causes) ? u.vio_causes.join(" ") : "") + " " + (Array.isArray(u.sd) ? u.sd.join(" ") : "")).toLowerCase();
            return hay.includes(uq);
          })
        : allUtils;
      if (uTitle) uTitle.textContent = (uq ? "Showing " + utils.length + " of " + allUtils.length : "All " + allUtils.length) + " Active Public Water Systems in " + c.name;
      if (uBody) {
        const q = (ctySearchEl ? ctySearchEl.value : "").trim().toLowerCase();
        uBody.innerHTML = utils.map((u) => {
          const vcList = Array.isArray(u.vio_causes) ? u.vio_causes : [];
          const mpList = Array.isArray(u.mp) ? u.mp : [];
          const sdList = Array.isArray(u.sd) ? u.sd : [];
          const enfList = Array.isArray(u.enft) ? u.enft : [];
          const hit = q && (u.name.toLowerCase().includes(q) || u.pwsid.toLowerCase().includes(q) || vcList.join(" ").toLowerCase().includes(q) || sdList.join(" ").toLowerCase().includes(q) || enfList.join(" ").toLowerCase().includes(q));
          const hubBadge = u.buyers > 0 ? ' <span class="pill pill-pass mono">Hub &middot; ' + u.buyers + ' buyer' + (u.buyers === 1 ? '' : 's') + '</span>' : '';
          const rawBadge = u.ut ? ' <span class="pill pill-warn mono">Untreated GW</span>' : '';
          const lslBadge = u.lsl ? ' <span class="pill pill-warn mono">LSL Notice</span>' : '';
          const sellerSub = u.seller ? '<div class="cell-sub">Buys from ' + escHtml(u.seller) + (u.seller_id ? ' (' + escHtml(u.seller_id) + ')' : '') + '</div>' : '';
          const mpSub = mpList.length > 0 ? '<div class="cell-sub txt-fail"><strong>' + escHtml(mpList.join(" · ")) + '</strong></div>' : '';
          const vcSub = vcList.length > 0 ? '<div class="cell-sub">' + escHtml(vcList.join(" · ")) + '</div>' : '';
          const sdSub = sdList.length > 0 ? '<div class="cell-sub txt-warn">Survey Def: ' + escHtml(sdList.join(" · ")) + '</div>' : '';
          const enfSub = u.enf > 0 ? '<div class="cell-sub txt-fail">Formal Enf (' + u.enf + '): ' + escHtml(enfList.join(", ")) + '</div>' : '';
          const openPill = u.ovio > 0 ? ' <span class="pill pill-fail mono">' + u.ovio + ' OPEN</span>' : '';
          const t1Pill = u.t1 > 0 ? ' <span class="pill pill-fail mono">' + u.t1 + ' T1 ACUTE</span>' : '';
          const vioBadge = ((u.vio > 0 || u.enf > 0 || u.t1 > 0) ? (u.vio > 0 ? '<span class="pill ' + (u.ovio > 0 ? 'pill-warn' : 'pill-fail') + ' mono">' + u.vio + (u.sv ? ' · SV' : '') + '</span>' : '') + openPill + t1Pill + enfSub + mpSub + vcSub : '<span class="muted mono">0</span>') + sdSub;
          const leadCls = u.lead !== null && u.lead > 10 ? "txt-fail" : u.lead !== null && u.lead > 5 ? "txt-warn" : "";
          const leadTxt = (u.lead !== null ? '<span class="' + leadCls + '"><strong>' + u.lead.toFixed(1) + ' ppb</strong></span>' + (u.lead_yr ? ' <span class="small muted">(' + u.lead_yr + ')</span>' : '') : '<span class="muted">—</span>') + lslBadge;
          const regPfasU = u.pfas !== null ? '<span class="' + (u.pfas_ex ? 'pill pill-fail mono' : 'mono') + '">' + u.pfas.toFixed(1) + ' ppt ' + escHtml(u.pfas_name || '') + '</span>' : '';
          const upSubU = u.up_n > 0 && u.up_ppt !== null ? '<div class="cell-sub">+' + u.up_n + ' unreg: ' + u.up_ppt.toFixed(1) + ' ' + escHtml(u.up_nm || '') + '</div>' : '';
          const liClsU = u.li !== null && u.li >= 60 ? "txt-fail" : u.li !== null && u.li >= 10 ? "txt-warn" : "";
          const liSubU = u.li !== null ? '<div class="cell-sub ' + liClsU + '">Li ' + u.li.toFixed(1) + ' ppb</div>' : '';
          const pfasTxt = (regPfasU || (!upSubU && !liSubU ? '<span class="muted">—</span>' : '')) + upSubU + liSubU;
          return '<tr class="' + (hit ? 'flash' : '') + '"><td><strong>' + escHtml(u.name) + '</strong>' + hubBadge + rawBadge + '<div class="small muted mono">' + escHtml(u.pwsid) + '</div>' + sellerSub + '</td><td class="num mono">' + u.pop.toLocaleString() + '</td><td class="mono small">' + escHtml(u.src) + '</td><td class="num">' + vioBadge + '</td><td class="num mono">' + leadTxt + '</td><td class="num">' + pfasTxt + '</td></tr>';
        }).join("");
      }
      runCountyWasm();
    }

    function renderCountyList() {
      if (!ctyData) return;
      const q = (ctySearchEl ? ctySearchEl.value : "").trim().toLowerCase();
      const isZip5 = /^\d{5}$/.test(q);
      if (isZip5 && !zipsCache && ctySection.dataset.zipsSrc) {
        ensureZipsIndex(ctySection.dataset.zipsSrc).then(() => renderCountyList());
        return;
      }
      const zipFips = isZip5 && zipsCache && zipsCache[q] ? zipsCache[q].split(",") : null;
      let matchFipsByUtil = null;
      if (q && !zipFips) {
        matchFipsByUtil = new Set();
        ctyData.utilities.forEach((u) => {
          const vcStr = Array.isArray(u.vio_causes) ? u.vio_causes.join(" ").toLowerCase() : "";
          if (u.name.toLowerCase().includes(q) || u.pwsid.toLowerCase().includes(q) || vcStr.includes(q)) matchFipsByUtil.add(u.fips);
        });
      }
      const list = ctyData.counties.filter((c) => {
        if (zipFips) return zipFips.includes(c.fips);
        if (ctyFilter === "pfas" && c.pfas_ex <= 0) return false;
        if (ctyFilter === "li10" && (!c.li10 || c.li10 <= 0)) return false;
        if (ctyFilter === "lead" && c.lead_gt5 <= 0) return false;
        if (ctyFilter === "lsl" && (!c.lsl || c.lsl <= 0)) return false;
        if (ctyFilter === "vio" && c.vio_cws <= 0) return false;
        if (ctyFilter === "open" && (!c.ovio_cws || c.ovio_cws <= 0)) return false;
        if (ctyFilter === "enf" && (!c.enf || c.enf <= 0)) return false;
        if (ctyFilter === "t1" && (!c.t1 || c.t1 <= 0)) return false;
        if (ctyFilter === "dac" && !c.dac) return false;
        if (ctyFilter === "sigdef" && (!c.sd || c.sd <= 0)) return false;
        if (ctyFilter === "wells30" && (!c.wells || !c.pop || (c.wells / c.pop) < 0.30)) return false;
        if (ctyFilter === "frag" && c.small_cws < 10) return false;
        if (q) {
          const vcCo = Array.isArray(c.vio_causes) ? c.vio_causes.join(" ").toLowerCase() : "";
          const daCo = Array.isArray(c.da) ? c.da.join(" ").toLowerCase() : "";
          const hitCo = c.name.toLowerCase().includes(q) || c.fips.includes(q) || vcCo.includes(q) || daCo.includes(q);
          if (!hitCo && (!matchFipsByUtil || !matchFipsByUtil.has(c.fips))) return false;
        }
        return true;
      }).sort((a, b) => {
        if (ctySort === "pfas") return (b.pfas || -1) - (a.pfas || -1) || b.pop - a.pop;
        if (ctySort === "lead") return (b.lead || -1) - (a.lead || -1) || b.pop - a.pop;
        if (ctySort === "sigdef") return (b.sd || 0) - (a.sd || 0) || b.pop - a.pop;
        if (ctySort === "wells") return (b.wells || -1) - (a.wells || -1) || b.pop - a.pop;
        if (ctySort === "home") return (b.home_l || -1) - (a.home_l || -1) || b.pop - a.pop;
        if (ctySort === "small") return b.small_cws - a.small_cws || b.pop - a.pop;
        if (ctySort === "pop") return b.pop - a.pop;
        return ctyRiskScore(b) - ctyRiskScore(a) || b.pop - a.pop;
      });

      const tbody = document.getElementById("cty-list-tbody");
      if (tbody) {
        tbody.innerHTML = list.map((c) => {
          const leadStr = c.lead !== null ? '<span class="' + (c.lead > 10 ? 'txt-fail' : c.lead > 5 ? 'txt-warn' : '') + '">' + c.lead.toFixed(1) + '</span>' : '<span class="muted">—</span>';
          const pfasStr = c.pfas !== null ? '<span class="' + (c.pfas_ex > 0 ? 'txt-fail' : '') + '">' + c.pfas.toFixed(1) + '</span>' : '<span class="muted">—</span>';
          const vioStr = c.vio_cws > 0 ? '<span class="txt-warn"><strong>' + c.vio_cws + '</strong></span>' : '<span class="muted">0</span>';
          return '<tr class="cty-row' + (c.fips === activeFips ? ' active' : '') + '" data-cty-row="' + c.fips + '"><td><strong>' + escHtml(c.name.replace(/ County$/, '')) + '</strong></td><td class="num mono small">' + (c.pop >= 1000 ? Math.round(c.pop / 1000) + 'k' : c.pop) + '</td><td class="num mono small">' + c.cws + '</td><td class="num mono small">' + vioStr + '</td><td class="num mono small">' + leadStr + '</td><td class="num mono small">' + pfasStr + '</td></tr>';
        }).join("");
        tbody.querySelectorAll("[data-cty-row]").forEach((tr) => {
          tr.addEventListener("click", () => selectCounty(tr.dataset.ctyRow, true));
        });
      }
      if (pendingFips && list.some((x) => x.fips === pendingFips)) {
        const target = pendingFips;
        pendingFips = "";
        selectCounty(target, false);
      } else if (list.length > 0 && !list.some((x) => x.fips === activeFips)) {
        selectCounty(list[0].fips, false);
      } else if (activeFips) {
        selectCounty(activeFips, false);
      }
    }

    window.__awSelectCounty = function (fips) {
      if (fips) pendingFips = fips;
      if (ctyData && fips) {
        selectCounty(fips, false);
      } else {
        loadCountiesOnce();
      }
    };

    window.__awSearchCounties = function (query) {
      ctyFilter = "all";
      document.querySelectorAll("[data-cty-filter]").forEach((b) => {
        b.classList.toggle("active", b.dataset.ctyFilter === "all");
      });
      if (ctySearchEl) ctySearchEl.value = query || "";
      if (ctyData) {
        renderCountyList();
      } else {
        loadCountiesOnce();
      }
    };

    async function loadCountiesOnce() {
      if (ctyLoaded) { runCountyWasm(); return; }
      ctyLoaded = true;
      const fb = document.getElementById("cty-fallback");
      const ws = document.getElementById("cty-workspace");
      try {
        const src = ctySection.dataset.countiesSrc || "counties.json";
        const resp = await fetch(src);
        if (!resp.ok) throw new Error("HTTP " + resp.status);
        ctyData = await resp.json();
        if (fb) fb.hidden = true;
        if (ws) ws.hidden = false;
        renderCountyList();
      } catch (err) {
        if (fb) fb.hidden = false;
        if (ws) ws.hidden = true;
        const msg = document.getElementById("cty-fallback-msg");
        if (msg) msg.textContent = "Could not load counties.json (" + err.message + "). View via GitHub Pages or a local HTTP server in site/.";
      }
    }

    document.querySelectorAll("[data-cty-filter]").forEach((btn) => {
      btn.addEventListener("click", () => {
        ctyFilter = btn.dataset.ctyFilter;
        document.querySelectorAll("[data-cty-filter]").forEach((b) => b.classList.toggle("active", b === btn));
        renderCountyList();
      });
    });
    document.querySelectorAll("[data-cty-sort]").forEach((btn) => {
      btn.addEventListener("click", () => {
        ctySort = btn.dataset.ctySort;
        document.querySelectorAll("[data-cty-sort]").forEach((b) => b.classList.toggle("active", b === btn));
        renderCountyList();
      });
    });
    if (ctySearchEl) ctySearchEl.addEventListener("input", renderCountyList);
    const ctyCopyLinkBtn = document.getElementById("cty-copy-link");
    if (ctyCopyLinkBtn) {
      ctyCopyLinkBtn.addEventListener("click", () => {
        if (!activeFips) return;
        copyTextWithFeedback(ctyCopyLinkBtn, buildShareUrl("#counties/" + activeFips));
      });
    }
    const ctyExportBtn = document.getElementById("cty-export-csv");
    if (ctyExportBtn) {
      ctyExportBtn.addEventListener("click", () => {
        if (!ctyData || !activeFips) return;
        const c = ctyData.counties.find((x) => x.fips === activeFips);
        const utils = ctyData.utilities.filter((u) => u.fips === activeFips);
        if (!c || !utils.length) return;
        const headers = [
          "county_fips",
          "county_name",
          "pwsid",
          "utility_name",
          "population",
          "source_type",
          "wholesale_seller_pwsid",
          "wholesale_seller_name",
          "wholesale_buyers_count",
          "untreated_gw",
          "health_vio_3yr",
          "open_vio",
          "serious_violator",
          "vio_causes",
          "mcl_peaks",
          "survey_deficiencies",
          "lead_90th_ppb",
          "lead_year",
          "pfas_peak_ppt",
          "pfas_peak_name",
          "pfas_exceeds_epa_mcl",
          "unreg_pfas_count",
          "unreg_pfas_peak_ppt",
          "unreg_pfas_peak_name",
          "lithium_peak_ppb",
          "lsl_notice",
          "formal_enf_3yr",
          "formal_enf_types",
          "tier1_acute_3yr",
        ];
        const rows = utils.map((u) => [
          c.fips,
          c.name,
          u.pwsid,
          u.name,
          u.pop,
          u.src,
          u.seller_id || "",
          u.seller || "",
          u.buyers || 0,
          u.ut ? "yes" : "no",
          u.vio,
          u.ovio || 0,
          u.sv ? "yes" : "no",
          Array.isArray(u.vio_causes) ? u.vio_causes.join("; ") : "",
          Array.isArray(u.mp) ? u.mp.join("; ") : "",
          Array.isArray(u.sd) ? u.sd.join("; ") : "",
          u.lead !== null ? u.lead : "",
          u.lead_yr !== null ? u.lead_yr : "",
          u.pfas !== null ? u.pfas : "",
          u.pfas_name || "",
          u.pfas_ex ? "yes" : "no",
          u.up_n || 0,
          u.up_ppt !== null ? u.up_ppt : "",
          u.up_nm || "",
          u.li !== null ? u.li : "",
          u.lsl ? "yes" : "no",
          u.enf || 0,
          Array.isArray(u.enft) ? u.enft.join("; ") : "",
          u.t1 || 0,
        ]);
        downloadCsv(slugifyName(c.name) + "-" + c.fips + "-utilities.csv", headers, rows);
      });
    }
    if (ctySortSel) {
      ctySortSel.addEventListener("change", () => {
        ctySort = ctySortSel.value || "risk";
        renderCountyList();
      });
    }
    if (ctyUtilFilterEl) {
      ctyUtilFilterEl.addEventListener("input", () => {
        if (activeFips) selectCounty(activeFips, "util-filter");
      });
    }
    const CTY_PRESETS = {
      status_quo: { consol: 15, ebct: 2, lslr: 20, well: 10, grant: 15 },
      balanced: { consol: 90, ebct: 15, lslr: 10, well: 80, grant: 55 },
      max: { consol: 100, ebct: 18, lslr: 6, well: 95, grant: 75 },
    };
    document.querySelectorAll("[data-cty-preset]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const p = CTY_PRESETS[btn.dataset.ctyPreset];
        if (!p) return;
        document.querySelectorAll("[data-cty-preset]").forEach((b) => b.classList.toggle("active", b === btn));
        if (sConsol) sConsol.value = String(p.consol);
        if (sEbct) sEbct.value = String(p.ebct);
        if (sLslr) sLslr.value = String(p.lslr);
        if (sWell) sWell.value = String(p.well);
        if (sGrant) sGrant.value = String(p.grant);
        runCountyWasm();
      });
    });
    [sConsol, sEbct, sLslr, sWell, sGrant].forEach((el) => {
      if (el) el.addEventListener("input", () => {
        document.querySelectorAll("[data-cty-preset]").forEach((b) => b.classList.remove("active"));
        runCountyWasm();
      });
    });
    document.querySelectorAll('[data-nav="counties"]').forEach((btn) => {
      btn.addEventListener("click", loadCountiesOnce);
    });
    if ((location.hash || "").startsWith("#counties")) {
      loadCountiesOnce();
    }
    window.addEventListener("hashchange", () => {
      if ((location.hash || "").startsWith("#counties")) loadCountiesOnce();
    });
    window.addEventListener("aw-wasm-ready", runCountyWasm);
  }

  if (document.getElementById("view-sandbox")) {
    initWasmSandbox();
  }
  if (panels.length > 0) {
    routeFromHash();
  }
})();
