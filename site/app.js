(function () {
  "use strict";

  const navTabs = Array.from(document.querySelectorAll("[data-nav]"));
  const panels = Array.from(document.querySelectorAll("[data-view]"));
  const views = panels.map((p) => p.dataset.view);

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
    } else if (view === "sandbox" && sub && typeof selectSandboxModel === "function") {
      selectSandboxModel(sub, false);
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
    spec.presets.forEach((p) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "chip";
      btn.textContent = p.label;
      btn.addEventListener("click", () => {
        Object.assign(sbState[modelId], p.vals);
        renderSandboxControls(modelId);
        runSandboxEval();
      });
      presetsEl.appendChild(btn);
    });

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
          runSandboxEval();
        });
        wrap.appendChild(inp);
      }
      controlsEl.appendChild(wrap);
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

    function showTileReadout(tile) {
      if (!readout) return;
      const cfg = LENS_META[activeLens];
      const lbl = tile.dataset[cfg.lbl] || "—";
      readout.innerHTML =
        "<strong>" + escHtml(tile.dataset.state || "") + "</strong> " +
        "<span class=\"mono\">[" + escHtml(tile.dataset.tier || "") + " · " + escHtml(tile.dataset.rank || "") + "]</span> — " +
        escHtml(cfg.title) + ": <strong class=\"mono\">" + escHtml(lbl) + "</strong> · Top driver: " +
        escHtml(tile.dataset.driver || "");
    }

    mapLensBtns.forEach((btn) => {
      btn.addEventListener("click", () => applyMapLens(btn.dataset.mapLens));
    });
    tiles.forEach((tile) => {
      tile.addEventListener("mouseenter", () => showTileReadout(tile));
      tile.addEventListener("focus", () => showTileReadout(tile));
    });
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

  if (document.getElementById("view-sandbox")) {
    initWasmSandbox();
  }
  if (panels.length > 0) {
    routeFromHash();
  }
})();
