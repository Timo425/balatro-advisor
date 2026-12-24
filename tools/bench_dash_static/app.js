(() => {
  "use strict";

  const state = { data: null, selections: new Map(), timer: null };
  const byId = id => document.getElementById(id);
  const make = (tag, className, text) => {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined && text !== null) node.textContent = String(text);
    return node;
  };
  const svg = (tag, attrs = {}, text) => {
    const node = document.createElementNS("http://www.w3.org/2000/svg", tag);
    Object.entries(attrs).forEach(([key, value]) => node.setAttribute(key, String(value)));
    if (text !== undefined) node.textContent = String(text);
    return node;
  };
  const clear = node => node.replaceChildren();
  const finite = value => typeof value === "number" && Number.isFinite(value);
  const shortSeed = seed => (String(seed).match(/(\d+)$/) || [null, String(seed).slice(0, 4)])[1];
  const stateText = cell => cell.state === "won" ? "W" : cell.state === "lost" ? `L${cell.ante ?? ""}` :
    cell.state === "live" ? `A${cell.ante ?? lastAnte(cell) ?? ""}` : cell.state === "failed" ? "!" : "·";
  const lastAnte = cell => {
    const points = cell.progress?.points || [];
    return points.length ? points[points.length - 1].ante : null;
  };
  const cellTitle = (cell, data) => {
    const base = cell.baseline ? `\nBaseline: ${cell.baseline.won ? "won" : `Ante ${cell.baseline.ante ?? "?"}`}` : "";
    return `${cell.seed} · ${cell.worker} · ${cell.state}${cell.ante ? ` · Ante ${cell.ante}` : ""}` +
      `${base}\nOverrides/fallbacks: ${cell.overrides.length} · retries: ${cell.retry}` +
      `${data.baseline ? `\nBaseline series: ${data.baseline.label}` : ""}`;
  };

  function renderBatch(data) {
    const b = data.batch;
    byId("batch").textContent = [b.label, b.kind, b.model, b.deck && b.stake ? `${b.deck}/${b.stake}` : null,
      b.commit].filter(Boolean).join(" · ");
    const warnings = byId("warnings");
    clear(warnings);
    warnings.hidden = !(b.warnings || []).length;
    (b.warnings || []).forEach(warning => warnings.appendChild(make("div", "", warning)));
    byId("board-note").textContent = `${data.cells.length} cells${data.baseline ? ` · vs ${data.baseline.label}` : " · no baseline"}`;
  }

  function renderCards(data) {
    const root = byId("cards");
    clear(root);
    data.cards.forEach(card => {
      const node = make("div", "card");
      node.title = card.detail || "";
      node.appendChild(make("div", "label", card.label));
      node.appendChild(make("div", "value", card.value));
      node.appendChild(make("div", "detail", card.detail));
      root.appendChild(node);
    });
  }

  function renderSeeds(data) {
    const root = byId("seeds");
    clear(root);
    data.cells.forEach(cell => {
      const button = make("button", `seed ${cell.state}${cell.remote_live ? " remote" : ""}`);
      button.type = "button";
      button.dataset.key = cell.key;
      button.title = cellTitle(cell, data);
      if (cell.comparison === "current") button.classList.add("current-point");
      if (cell.comparison === "baseline") button.classList.add("baseline-point");
      if (cell.comparison === "tie") button.classList.add("tie");
      button.appendChild(make("span", "num", shortSeed(cell.seed)));
      button.appendChild(make("span", "status", stateText(cell)));
      button.addEventListener("click", () => {
        state.selections.set(cell.worker, cell.key);
        renderWorkers(data);
        const lane = Array.from(document.querySelectorAll(".worker")).find(node => node.dataset.worker === cell.worker);
        if (lane) lane.scrollIntoView({ block: "nearest", behavior: "smooth" });
      });
      root.appendChild(button);
    });
  }

  function defaultCell(rows) {
    const live = rows.filter(cell => cell.state === "live" && cell.content);
    if (live.length) return live[live.length - 1];
    const finished = rows.filter(cell => cell.state === "won" || cell.state === "lost");
    if (finished.length) return finished[finished.length - 1];
    return rows[rows.length - 1] || null;
  }

  function linePath(points, x, y) {
    let path = "", drawing = false;
    points.slice().sort((a, b) => a.x - b.x).forEach(point => {
      if (!finite(point.value)) { drawing = false; return; }
      path += `${drawing ? "L" : "M"}${x(point.x).toFixed(2)},${y(point.value).toFixed(2)}`;
      drawing = true;
    });
    return path;
  }

  function renderChart(root, cell, data) {
    clear(root);
    const progress = cell.progress || { points: [] };
    const capabilities = data.capabilities || {};
    if (!progress.points || !progress.points.length || !progress.metric || !progress.covered) {
      root.appendChild(make("div", "empty", `metric unavailable · ${progress.source || "no logged projection"}`));
      renderAnteBar(root, cell, data);
      renderStats(root, cell);
      return;
    }
    const W = 800, H = 190, left = 36, right = 12, top = 12, bottom = 30;
    const plotW = W - left - right, plotH = H - top - bottom;
    const values = progress.points.map(point => point.value).filter(finite);
    const scoreMetric = progress.metric.includes("score");
    const yMax = scoreMetric ? Math.max(1, ...values) : 1;
    const x = value => left + Math.max(0, Math.min(24, value)) / 24 * plotW;
    const y = value => top + (1 - Math.max(0, Math.min(yMax, value)) / yMax) * plotH;
    const image = svg("svg", { class: "chart", viewBox: `0 0 ${W} ${H}`, role: "img",
      "aria-label": `${cell.seed} ${progress.metric}` });
    for (let ante = 0; ante <= 8; ante++) {
      const gx = x(ante * 3);
      image.appendChild(svg("line", { x1: gx, x2: gx, y1: top, y2: top + plotH, class: "grid" }));
      if (ante < 8) image.appendChild(svg("text", { x: x(ante * 3 + 1.5), y: H - 8, "text-anchor": "middle" }, `A${ante + 1}`));
    }
    [0, 0.5, 1].forEach(fraction => {
      const gy = top + fraction * plotH;
      image.appendChild(svg("line", { x1: left, x2: W - right, y1: gy, y2: gy, class: "grid" }));
      const value = yMax * (1 - fraction);
      image.appendChild(svg("text", { x: 3, y: gy + 3 }, `${Math.round(value * 100)}%`));
    });
    image.appendChild(svg("line", { x1: left, x2: W - right, y1: top + plotH, y2: top + plotH, class: "axis" }));
    const ghost = cell.baseline_progress?.points || [];
    if (capabilities.baseline && ghost.length) image.appendChild(svg("path", { d: linePath(ghost, x, y), class: "ghost" }));
    image.appendChild(svg("path", { d: linePath(progress.points, x, y), class: "nano" }));
    const pins = new Map();
    (capabilities.overrides ? cell.overrides || [] : []).forEach(override => {
      const boundary = Math.max(0, Math.min(24, override.boundary || 0));
      if (!pins.has(boundary)) pins.set(boundary, []);
      pins.get(boundary).push(override);
    });
    pins.forEach((overrides, boundary) => {
      const nearest = progress.points.filter(point => finite(point.value))
        .sort((a, b) => Math.abs(a.x - boundary) - Math.abs(b.x - boundary))[0];
      const py = nearest ? y(nearest.value) : top + plotH;
      const pin = svg("circle", { cx: x(boundary), cy: py, r: 5,
        class: `override${overrides.some(override => override.fallback) ? " fallback" : ""}` });
      pin.appendChild(svg("title", {}, overrides.map(override =>
        `${override.screen || "decision"} A${override.ante || "?"}: ${override.advisor || "?"} → ${override.pick || "?"}${override.fallback ? " (fallback)" : ""}`
      ).join("\n")));
      image.appendChild(pin);
    });
    root.appendChild(image);
    const positioning = `${progress.unpositioned ? ` · ${progress.unpositioned} unpositioned omitted` : ""}` +
      `${progress.points.some(point => point.slot_inferred) ? " · blind slots inferred from sequence" : ""}`;
    root.appendChild(make("div", "metric", `${cell.state === "live" ? "Live" : "Finished"}: ${cell.seed} · ${progress.metric} · ${progress.source}` +
      `${capabilities.baseline && ghost.length ? " · dashed: saved baseline" : ""}${pins.size ? " · pins: advisor → choice" : ""}${positioning}`));
    renderAnteBar(root, cell, data);
    renderStats(root, cell);
  }

  function renderAnteBar(root, cell, data) {
    const points = cell.progress?.points || [];
    const furthest = points.length ? Math.max(...points.map(point => point.blind_index)) : null;
    const bar = make("div", "ante-bar");
    const slotNames = ["Small", "Big", "Boss"];
    for (let ante = 1; ante <= 8; ante++) {
      const segment = make("div", "ante");
      segment.appendChild(make("div", "ante-label", `A${ante}`));
      const blinds = make("div", "blinds");
      for (let slot = 0; slot < 3; slot++) {
        const index = (ante - 1) * 3 + slot;
        let status = "";
        if (cell.state === "won") status = "clear";
        else if (furthest !== null && index < furthest) status = "done";
        else if (furthest === index && cell.state === "live") status = "active";
        else if (furthest === index && (cell.state === "lost" || cell.state === "failed")) status = "dead";
        const blind = make("span", `blind ${status}`);
        blind.title = `Ante ${ante} ${slotNames[slot]}${status ? ` · ${status}` : ""}`;
        blinds.appendChild(blind);
      }
      segment.appendChild(blinds);
      bar.appendChild(segment);
    }
    const basePoints = cell.baseline_progress?.points || [];
    if (basePoints.length || cell.baseline) {
      const baseFurthest = basePoints.length ? Math.max(...basePoints.map(point => point.blind_index)) :
        cell.baseline?.ante ? (cell.baseline.ante - 1) * 3 + 2 : null;
      if (baseFurthest !== null) {
        const tick = make("span", "baseline-tick");
        tick.style.left = `${Math.min(100, (baseFurthest + 1) / 24 * 100)}%`;
        tick.title = `Baseline reached Ante ${Math.floor(baseFurthest / 3) + 1}`;
        bar.appendChild(tick);
      }
    }
    root.appendChild(bar);
  }

  function renderStats(root, cell) {
    const points = cell.progress?.points || [];
    const last = points[points.length - 1] || {};
    const record = cell.record || {};
    const parts = [`Ante ${last.ante || cell.ante || "?"} ${last.blind || last.slot || ""}`];
    if (finite(last.money)) parts.push(`$${last.money}`);
    if (finite(last.hands)) parts.push(`${last.hands} hands`);
    if (finite(last.discards)) parts.push(`${last.discards} discards`);
    if (record.jokers?.length) parts.push(record.jokers.join(", "));
    root.appendChild(make("div", "stats", parts.join(" · ")));
  }

  function renderWorkers(data) {
    const root = byId("workers");
    clear(root);
    if (!data.workers.length) {
      root.appendChild(make("div", "empty", "no workers reported"));
      return;
    }
    data.workers.forEach(worker => {
      const rows = data.cells.filter(cell => cell.worker === worker.id);
      const lane = make("section", "worker");
      lane.dataset.worker = worker.id;
      const head = make("div", "worker-head");
      head.appendChild(make("h2", "", worker.name));
      head.appendChild(make("span", `badge${worker.active ? " live" : ""}`, worker.active ? "live" : "idle"));
      lane.appendChild(head);
      const remote = rows.find(cell => cell.remote_live);
      if (remote) {
        const age = remote.heartbeat_age === null || remote.heartbeat_age === undefined ? "unknown" : `${remote.heartbeat_age}s`;
        lane.appendChild(make("div", "remote-status", `${remote.seed} · remote active · heartbeat ${age} · bytes not exposed locally`));
      }
      const picker = make("select");
      picker.setAttribute("aria-label", `${worker.name} seed`);
      const automatic = defaultCell(rows);
      const auto = make("option", "", `Auto · ${automatic ? `${automatic.seed} (${automatic.state})` : "none"}`);
      auto.value = "auto";
      picker.appendChild(auto);
      rows.forEach(cell => {
        const option = make("option", "", `${cell.seed} · ${cell.state}${cell.ante ? ` A${cell.ante}` : ""}`);
        option.value = cell.key;
        picker.appendChild(option);
      });
      let selected = state.selections.get(worker.id) || "auto";
      if (selected !== "auto" && !rows.some(cell => cell.key === selected)) selected = "auto";
      picker.value = selected;
      picker.addEventListener("change", () => {
        state.selections.set(worker.id, picker.value);
        renderWorkers(data);
      });
      lane.appendChild(picker);
      const chosen = selected === "auto" ? automatic : rows.find(cell => cell.key === selected);
      const chart = make("div", "chart-wrap");
      if (chosen) renderChart(chart, chosen, data);
      else chart.appendChild(make("div", "empty", "no run data"));
      lane.appendChild(chart);
      root.appendChild(lane);
    });
  }

  function renderAnomalies(data) {
    const root = byId("anomalies");
    clear(root);
    const anomalies = (data.anomalies || []).slice().reverse().slice(0, 12);
    if (!anomalies.length) root.textContent = "none";
    anomalies.forEach(anomaly => root.appendChild(make("div", "anomaly", anomaly)));
  }

  function render(data) {
    state.data = data;
    renderBatch(data);
    renderCards(data);
    renderSeeds(data);
    renderWorkers(data);
    renderAnomalies(data);
    byId("refresh").textContent = `updated ${new Date(data.generated * 1000).toLocaleTimeString()}`;
    byId("refresh").classList.toggle("live", Boolean(data.capabilities?.live));
  }

  async function refresh() {
    clearTimeout(state.timer);
    try {
      const response = await fetch("/api/data", { credentials: "same-origin", cache: "no-store" });
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      render(await response.json());
    } catch (error) {
      byId("refresh").textContent = `refresh failed: ${error.message}`;
      byId("refresh").classList.add("live");
    } finally {
      state.timer = setTimeout(refresh, 10000);
    }
  }

  window.__benchDash = { refresh, get data() { return state.data; }, selections: state.selections };
  refresh();
})();
