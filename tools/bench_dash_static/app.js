(() => {
  "use strict";

  const REFRESH_MS = 10000;
  const CHART_HEIGHT = 170;
  const CHART_MARGIN = { left: 50, right: 16, top: 24, bottom: 29 };
  const BLIND_SLOTS = 24;
  const BLIND_NAMES = ["Small Blind", "Big Blind", "Boss Blind"];
  const AUTO = "__auto__";
  const COLORS = ["#38bdf8", "#a78bfa", "#34d399", "#f472b6", "#f59e0b", "#22d3ee", "#fb7185", "#a3e635"];
  const state = { data: null, selections: new Map(), refreshing: false };
  const byId = id => document.getElementById(id);
  const finite = value => typeof value === "number" && Number.isFinite(value);
  const number = value => value === null || value === undefined || value === "" ? NaN : Number(value);
  const esc = value => String(value ?? "").replace(/[&<>"']/g, character => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"
  })[character]);
  const naturalCompare = (left, right) => String(left).localeCompare(String(right), undefined, { numeric: true });
  const shortSeed = seed => String(seed).match(/(\d+)$/)?.[1] || String(seed).slice(0, 4);
  const isLive = cell => cell.state === "live";
  const isFinished = cell => ["won", "lost", "failed"].includes(cell.state);
  const currentName = data => data.batch.current_name || (data.batch.kind === "llm" ? "LLM" : "New");
  const baselineName = data => data.baseline?.label?.startsWith("bench-") ? "Bot" : "Baseline";

  function botResult(bot) {
    if (!bot) return "no saved run";
    return `${bot.won ? "W" : "L"} A${bot.ante ?? "?"}`;
  }

  function formatBytes(value) {
    if (value === null || value === undefined) return "bytes ?";
    if (value >= 1000000) return `${(value / 1000000).toFixed(1)} MB`;
    if (value >= 1000) return `${(value / 1000).toFixed(1)} kB`;
    return `${Math.round(value)} B`;
  }

  function money(value) {
    return value === null || value === undefined ? "not logged" : `$${value}`;
  }

  function finishedRows(rows) {
    return rows.filter(isFinished).slice().sort((left, right) =>
      (Number(right.record?.time) || 0) - (Number(left.record?.time) || 0) ||
      naturalCompare(left.seed, right.seed) || naturalCompare(left.key, right.key));
  }

  function lastAnte(cell) {
    const points = cell.progress?.points || [];
    return points.length ? points[points.length - 1].ante : null;
  }

  function renderBatch(data) {
    const batch = data.batch;
    byId("batch").textContent = [batch.label, batch.kind, batch.model, batch.thinking,
      batch.deck && batch.stake ? `${batch.deck}/${batch.stake}` : null,
      batch.commit ? String(batch.commit).slice(0, 7) : null].filter(Boolean).join(" · ");
    const warnings = byId("warnings");
    warnings.replaceChildren();
    warnings.hidden = !(batch.warnings || []).length;
    (batch.warnings || []).forEach(warning => {
      const node = document.createElement("div");
      node.textContent = warning;
      warnings.appendChild(node);
    });
    byId("board-note").textContent = `${data.cells.length} seeds${data.baseline ? ` · vs ${data.baseline.label}` : " · no baseline"}`;
    byId("seed-legend").textContent = `Blue live · green ${currentName(data)} · red ${baselineName(data)} · amber tie`;
  }

  function renderCards(data) {
    const root = byId("score");
    root.style.setProperty("--card-count", Math.max(1, data.cards.length));
    root.innerHTML = data.cards.map(card => `<div class="score-card${card.id === "colab" ? " colab" : ""}${card.tooltip ? " has-tooltip" : ""}" title="${esc(card.tooltip || card.detail || "")}">
      <span class="label">${esc(card.label)}</span>
      <span class="value">${esc(card.value)}</span>
      <span class="detail">${esc(card.detail)}</span>
    </div>`).join("");
  }

  function cellTitle(cell, data) {
    const status = cell.status || {};
    const worker = data.workers.find(candidate => candidate.id === cell.worker);
    let nanoDetail = cell.retry ? `Queued · retry ${cell.retry}` : "Queued";
    if (cell.state === "won" || cell.state === "lost") {
      nanoDetail = `${cell.state === "won" ? "Won" : "Lost"} at Ante ${cell.ante ?? "?"}${cell.minutes ? ` · ${cell.minutes} min` : ""}`;
    } else if (isLive(cell)) {
      nanoDetail = `Live${status.ante ? ` at Ante ${status.ante}` : ""} · ${status.phase || "remote status only"}`;
    } else if (cell.state === "failed") {
      nanoDetail = `Failed after ${cell.retry} tries`;
    }
    const overrides = status.decisions === null || status.decisions === undefined
      ? "unavailable" : `${status.overrides ?? "?"}/${status.decisions}`;
    const comparison = cell.comparison
      ? `${cell.comparison === "current" ? currentName(data) : cell.comparison === "baseline" ? baselineName(data) : "Tie"}${cell.comparison_kind ? ` · ${cell.comparison_kind}` : ""}`
      : "unscored";
    const remoteWorker = worker?.kind === "remote";
    const action = !cell.worker ? "" : isFinished(cell) ? "Click to inspect finished run" :
      isLive(cell) ? (remoteWorker ? "Click for Auto · latest finished" : "Click for live view") : "";
    return [cell.seed, `${currentName(data)}: ${nanoDetail}`,
      data.baseline ? `${baselineName(data)} ${data.baseline.commit || ""}: ${botResult(cell.baseline)}${cell.baseline?.minutes ? ` · ${cell.baseline.minutes} min` : ""}` : "",
      `Overrides/decisions: ${overrides}`, `Retries: ${cell.retry}`, `Head-to-head: ${comparison}`,
      `Worker: ${worker?.name || "queue"}`, action].filter(Boolean).join("\n");
  }

  function renderSeeds(data) {
    const strip = byId("seed-strip");
    const cells = data.cells.slice().sort((left, right) =>
      naturalCompare(left.seed, right.seed) || naturalCompare(left.worker || "", right.worker || "") || naturalCompare(left.key, right.key));
    strip.innerHTML = cells.map(cell => {
      let status = "·";
      if (cell.state === "won") status = "W";
      else if (cell.state === "lost") status = `L${cell.ante ?? ""}`;
      else if (isLive(cell)) status = `A${cell.status?.ante ?? cell.ante ?? lastAnte(cell) ?? "?"}`;
      else if (cell.state === "failed") status = "X";
      else if (cell.retry) status = `R${cell.retry}`;
      const pointClass = cell.comparison === "current" ? "point-n" : cell.comparison === "baseline" ? "point-b" : cell.comparison === "tie" ? "tie" : "";
      const clickable = Boolean(cell.worker && (isLive(cell) || isFinished(cell)) && data.workers.some(worker => worker.id === cell.worker));
      const title = cellTitle(cell, data);
      return `<div class="seed-tile ${esc(cell.state)}${cell.remote_live ? " remote" : ""} ${pointClass}${clickable ? " clickable" : ""}"
        data-key="${esc(cell.key)}" title="${esc(title)}" aria-label="${esc(title)}" ${clickable ? 'role="button" tabindex="0"' : ""}>
        <span class="tile-number">${esc(shortSeed(cell.seed))}</span>
        <span class="tile-status">${esc(status)}</span>
      </div>`;
    }).join("");
    strip.querySelectorAll(".seed-tile.clickable").forEach(tile => {
      const activate = () => {
        const cell = data.cells.find(candidate => candidate.key === tile.dataset.key);
        if (cell) selectSeed(cell, true);
      };
      tile.addEventListener("click", activate);
      tile.addEventListener("keydown", event => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          activate();
        }
      });
    });
  }

  function scrollToWorker(workerId) {
    const lane = Array.from(document.querySelectorAll(".lane")).find(node => node.dataset.worker === workerId);
    if (lane) lane.scrollIntoView({ behavior: "smooth", block: "nearest" });
  }

  function selectSeed(cell, scroll = false) {
    if (!state.data || !cell.worker) return;
    const worker = state.data.workers.find(candidate => candidate.id === cell.worker);
    if (!worker) return;
    const selected = isLive(cell) && worker.kind === "remote" ? AUTO : cell.key;
    state.selections.set(cell.worker, selected);
    renderWorkers(state.data);
    if (scroll) scrollToWorker(cell.worker);
  }

  function selectRun(workerId, selected) {
    if (!state.data) return;
    state.selections.set(workerId, selected);
    renderWorkers(state.data);
  }

  function remoteBadgeHtml(cell, data) {
    const age = cell.heartbeat_age === null || cell.heartbeat_age === undefined ? null : Math.max(0, cell.heartbeat_age);
    const heartbeat = age === null ? "heartbeat ?" : `heartbeat ${age}s`;
    const title = `${cell.seed} · ${baselineName(data)} ${botResult(cell.baseline)}\nActive log content is remote; finished charts use local runs.`;
    return `<div class="remote-badge" title="${esc(title)}">
      <strong>${esc(cell.seed)} · remote live</strong>
      <span>${esc(heartbeat)}</span>
      <span>${esc(formatBytes(cell.remote_mark))}</span>
    </div>`;
  }

  function anteProgressHtml(cell, data) {
    const progress = cell.ante_progress || { slots: {}, won: false };
    const slots = progress.slots || {};
    const mark = cell.baseline_mark || null;
    const labels = { done: "Completed", skipped: "Skipped / not logged", died: "Run ended here",
      won: "Full 8-Ante clear", pending: "Not reached" };
    const segments = Array.from({ length: 8 }, (_, index) => {
      const ante = index + 1;
      const thirds = [0, 1, 2].map(third => {
        const slot = index * 3 + third;
        const info = slots[String(slot)] || { state: "pending", blind: BLIND_NAMES[third] };
        const blindState = info.state || "pending";
        const label = blindState === "active" ? (info.next ? "Next blind" : "Active blind") : (labels[blindState] || blindState);
        const tooltip = `${cell.seed} · A${ante} · ${info.blind}\n${label}`;
        return `<span class="ante-third ${esc(blindState)}" data-slot="${slot}" title="${esc(tooltip)}"></span>`;
      }).join("");
      let tick = "";
      const slot = number(mark?.slot);
      if (mark && finite(slot) && Math.floor(slot / 3) === index) {
        const offset = finite(number(mark.offset)) ? number(mark.offset) : 0.5;
        const left = ((slot % 3) + offset) / 3 * 100;
        const markAnte = Number(mark.ante) || Math.floor(slot / 3) + 1;
        const blind = mark.blind || BLIND_NAMES[slot % 3];
        const result = mark.won ? "Full 8-Ante clear" : "Run ended here";
        const tooltip = `${baselineName(data)} ${data.baseline?.commit || ""} · A${markAnte} · ${blind}\n${result}`;
        const edgeClass = left >= 100 ? " edge-end" : left <= 0 ? " edge-start" : "";
        tick = `<span class="bot-tick${edgeClass}" data-bot-slot="${slot}" style="left:${left.toFixed(2)}%" title="${esc(tooltip)}"></span>`;
      }
      return `<div class="ante-segment" data-ante="${ante}">${tick}<div class="ante-thirds">${thirds}</div><span class="ante-number">${ante}</span></div>`;
    }).join("");
    const nanoState = progress.won ? "full 8-Ante clear" : isFinished(cell)
      ? `ended at A${cell.status?.ante ?? "?"}` : `live at A${cell.status?.ante ?? "?"}`;
    const summary = `${cell.seed} · ${nanoState}${cell.baseline ? ` · ${baselineName(data)} ${botResult(cell.baseline)}` : ""}`;
    return `<div class="ante-progress${progress.won ? " won" : ""}" role="img" aria-label="${esc(summary)}" title="${esc(summary)}">${segments}</div>`;
  }

  function chartSvg(cell, data, color, width, label) {
    const height = CHART_HEIGHT;
    const margin = CHART_MARGIN;
    const plotWidth = width - margin.left - margin.right;
    const plotHeight = height - margin.top - margin.bottom;
    const progress = cell.progress || { points: [] };
    const baseline = cell.baseline_progress || { points: [] };
    const capabilities = data.capabilities || {};
    const mapPoints = series => (series || []).map(point => ({
      ...point, px: number(point.x), py: number(point.value)
    })).filter(point => finite(point.px)).sort((left, right) => left.px - right.px);
    const points = mapPoints(progress.points);
    const ghost = capabilities.baseline ? mapPoints(baseline.points) : [];
    const validPoints = points.filter(point => finite(point.py));
    const validGhost = ghost.filter(point => finite(point.py));
    const metric = progress.metric || baseline.metric || "no logged projection";
    const scoreMetric = metric.includes("score");
    const values = [...validPoints, ...validGhost].map(point => point.py);
    const yMax = scoreMetric ? Math.max(1, ...values) : 1;
    const x = value => margin.left + Math.max(0, Math.min(BLIND_SLOTS, number(value) || 0)) / BLIND_SLOTS * plotWidth;
    const y = value => margin.top + plotHeight - Math.max(0, Math.min(yMax, number(value) || 0)) / yMax * plotHeight;
    const path = series => {
      let pathData = "", drawing = false;
      series.forEach(point => {
        if (!finite(point.py)) { drawing = false; return; }
        pathData += `${drawing ? "L" : "M"}${x(point.px).toFixed(2)},${y(point.py).toFixed(2)}`;
        drawing = true;
      });
      return pathData;
    };
    const seriesYAt = (series, position) => {
      if (!series.length) return null;
      if (position <= series[0].px) return series[0].py;
      for (let index = 1; index < series.length; index += 1) {
        const right = series[index];
        if (position <= right.px) {
          const left = series[index - 1];
          const span = right.px - left.px;
          const fraction = span ? (position - left.px) / span : 0;
          return left.py + fraction * (right.py - left.py);
        }
      }
      return series[series.length - 1].py;
    };
    const sourceNotes = [label, `${metric} · ${progress.source || "no local source"}`];
    if (progress.unpositioned) sourceNotes.push(`${progress.unpositioned} unpositioned omitted`);
    if (validGhost.length) sourceNotes.push(`ghost · ${baseline.source || "saved baseline"}`);
    const title = label || `Blind projection · ${cell.seed}`;
    const clusters = new Map();
    if (capabilities.overrides) {
      (cell.overrides || []).forEach(pin => {
        const boundary = number(pin.boundary);
        if (!finite(boundary)) return;
        const position = Math.max(0, Math.min(BLIND_SLOTS, boundary));
        if (!clusters.has(position)) clusters.set(position, []);
        clusters.get(position).push(pin);
      });
    }
    const overrides = [...clusters.entries()].map(([boundary, group]) => ({
      boundary, group, px: boundary, py: seriesYAt(validPoints, boundary)
    })).filter(override => override.py !== null);
    const firstValidIndex = points.findIndex(point => finite(point.py));
    const hasOpeningOverride = validPoints.length > 0 && overrides.some(override => override.px < validPoints[0].px);
    // Leading null samples must not disconnect an opening pin from the first valued hand.
    const linePoints = hasOpeningOverride && firstValidIndex > 0 ? points.slice(firstValidIndex) : points;
    const nanoLine = [...linePoints, ...overrides.map(override => ({ px: override.px, py: override.py }))]
      .sort((left, right) => left.px - right.px);
    let svg = `<svg class="chart" viewBox="0 0 ${width} ${height}" preserveAspectRatio="none" role="img" aria-label="${esc(`${title} · ${metric}`)}" style="--worker-color:${esc(color)}">`;
    svg += `<title>${esc(sourceNotes.join("\n"))}</title>`;
    svg += `<text class="chart-title" x="${margin.left}" y="12">${esc(title)}</text>`;
    [0, 0.25, 0.5, 0.75, 1].forEach(tick => {
      const value = yMax * tick;
      svg += `<line class="grid" x1="${margin.left}" x2="${width - margin.right}" y1="${y(value)}" y2="${y(value)}"></line>`;
      svg += `<text x="${margin.left - 7}" y="${y(value) + 3}" text-anchor="end">${Math.round(value * 100)}%</text>`;
    });
    for (let boundary = 0; boundary <= BLIND_SLOTS; boundary += 3) {
      const gridX = x(boundary);
      svg += `<line class="ante-grid" data-boundary="${boundary}" x1="${gridX}" x2="${gridX}" y1="${margin.top}" y2="${height - margin.bottom}"></line>`;
    }
    svg += `<line class="axis" x1="${margin.left}" x2="${width - margin.right}" y1="${height - margin.bottom}" y2="${height - margin.bottom}"></line>`;
    for (let index = 0; index < 8; index += 1) {
      svg += `<text class="ante-grid-label" data-ante="${index + 1}" x="${x(index * 3 + 1.5)}" y="${height - 8}" text-anchor="middle">A${index + 1}</text>`;
    }
    if (validGhost.length > 1) svg += `<path class="ghost-line" d="${path(ghost)}"></path>`;
    else if (validGhost.length === 1) svg += `<circle class="ghost-point" cx="${x(validGhost[0].px)}" cy="${y(validGhost[0].py)}" r="3"></circle>`;
    if (validPoints.length + overrides.length > 1) svg += `<path class="nano-line" d="${path(nanoLine)}"></path>`;
    else if (validPoints.length === 1) svg += `<circle class="nano-point" cx="${x(validPoints[0].px)}" cy="${y(validPoints[0].py)}" r="4"></circle>`;
    validPoints.forEach(point => {
      if (!point.ante || !point.blind) return;
      const score = point.chips ?? point.score;
      const actionIndex = finite(number(point.action_index)) ? ` · #${Number(point.action_index) + 1}` : "";
      const tooltip = `A${point.ante} · ${point.blind}\nAction${actionIndex} · ${point.action || "log"}\nScore ${score ?? "?"}/${point.target ?? "?"}\n${scoreMetric ? "Score / target" : "Win chance"} ${(point.py * 100).toFixed(1)}%`;
      svg += `<circle class="point-hit" data-point="${esc(point.action_index ?? "")}" data-plot-x="${esc(point.px)}" cx="${x(point.px)}" cy="${y(point.py)}" r="6"><title>${esc(tooltip)}</title></circle>`;
    });
    overrides.forEach(override => {
      const count = override.group.length;
      const first = override.group[0];
      const afterSlot = override.boundary - 1;
      const location = afterSlot >= 0
        ? `After A${first.after_ante || Math.floor(afterSlot / 3) + 1} · ${first.after_blind || BLIND_NAMES[afterSlot % 3]}`
        : "Before A1 · Small Blind";
      const details = override.group.map(pin => `${pin.screen || "decision"} A${pin.ante || "?"}: ${pin.advisor || "?"} → ${pin.pick || "?"}${pin.fallback ? " (fallback)" : ""}`).join("\n");
      const tooltip = `${count} override${count === 1 ? "" : "s"} · ${location}\n${details}`;
      const radius = count > 1 ? 7 : 5;
      const pinX = x(override.px), pinY = y(override.py);
      const fallback = override.group.some(pin => pin.fallback) ? " fallback" : "";
      svg += `<circle class="override-pin${count > 1 ? " cluster" : ""}${fallback}" data-boundary="${override.boundary}" data-count="${count}" cx="${pinX}" cy="${pinY}" r="${radius}"><title>${esc(tooltip)}</title></circle>`;
      if (count > 1) svg += `<text class="override-count" x="${pinX}" y="${pinY + 2.5}" text-anchor="middle">${count}</text>`;
    });
    if (!validPoints.length) {
      svg += `<text class="empty-message" x="${margin.left + plotWidth / 2}" y="${height / 2}" text-anchor="middle">No local blind-win series</text>`;
    }
    return `${svg}</svg>`;
  }

  function statusItem(label, value, className = "") {
    return `<div class="status-item ${esc(className)}"><span class="status-label">${esc(label)}</span>${esc(value)}</div>`;
  }

  function statusHtml(cell) {
    const status = cell.status || {};
    const ante = status.ante ? `A${status.ante}` : "A?";
    const phase = status.phase || "unknown";
    let location = `${ante} · ${phase}`;
    if (status.blind && (phase === "blind" || phase === "ended")) location = `${ante} · ${status.blind}`;
    else if (status.blind) location += ` · last ${status.blind}`;
    const score = status.target !== null && status.target !== undefined
      ? `${status.score ?? "?"}/${status.target} · ${status.hands ?? "?"}h ${status.discards ?? "?"}d` : "not logged";
    const jokers = status.jokers && status.jokers.length ? status.jokers.join(", ") :
      (isLive(cell) ? "not logged live" : "none logged");
    const overrides = status.decisions === null || status.decisions === undefined ? "?" : `${status.overrides ?? "?"}/${status.decisions}`;
    const result = cell.state === "won" || cell.state === "lost"
      ? `${cell.state === "won" ? "Won" : "Lost"} · ${status.minutes ?? cell.minutes ?? "?"} min`
      : cell.state === "failed" ? "Failed" : isLive(cell) ? "Live" : cell.state;
    return `<div class="status-bar">${[
      statusItem("Ante / blind", location), statusItem("Score / hands", score), statusItem("Money", money(status.money)),
      statusItem("Jokers", jokers, "jokers"), statusItem("Ov / decisions", overrides), statusItem("Result", result)
    ].join("")}</div>`;
  }

  function renderWorkers(data) {
    const container = byId("lanes");
    const chartWidth = Math.max(240, Math.round(container.clientWidth - 26));
    const plotLeft = `${(CHART_MARGIN.left / chartWidth * 100).toFixed(4)}%`;
    const plotRight = `${(CHART_MARGIN.right / chartWidth * 100).toFixed(4)}%`;
    if (!data.workers.length) {
      container.innerHTML = `<div class="panel clean">No assigned workers reported.</div>`;
      return;
    }
    container.innerHTML = data.workers.map((worker, workerIndex) => {
      const color = COLORS[workerIndex % COLORS.length];
      const rows = data.cells.filter(cell => cell.worker === worker.id);
      const live = rows.filter(isLive);
      const localLive = live.filter(cell => cell.content);
      const finished = finishedRows(rows);
      const remote = live.find(cell => cell.remote_live) || null;
      const remoteWorker = worker.kind === "remote";
      const autoAvailable = remoteWorker && (live.length > 0 || finished.length > 0);
      const options = [
        ...(autoAvailable ? [{ id: AUTO, label: finished.length ? `Auto · latest (${finished[0].seed})` : "Auto · latest finished" }] : []),
        ...(!remoteWorker ? localLive.map(cell => ({ id: cell.key, label: `${cell.seed} · live` })) : []),
        ...finished.map(cell => ({ id: cell.key, label: cell.seed }))
      ];
      let selected = state.selections.get(worker.id);
      const fallback = remoteWorker ? (autoAvailable ? AUTO : null) :
        (localLive[0]?.key || finished[0]?.key || live[0]?.key || null);
      if (!options.some(option => option.id === selected)) selected = fallback;
      if (selected) state.selections.set(worker.id, selected);
      else state.selections.delete(worker.id);
      const autoSelected = remoteWorker && selected === AUTO;
      const liveSelected = !remoteWorker && live.some(cell => cell.key === selected);
      const chosen = autoSelected ? (finished[0] || null) : rows.find(cell => cell.key === selected) || null;
      let label = null;
      if (chosen) {
        if (autoSelected) label = `Showing last finished: ${chosen.seed}`;
        else if (liveSelected) label = `Live · ${chosen.seed}`;
        else if (remoteWorker) label = `Pinned finished: ${chosen.seed}`;
        else label = `Showing finished: ${chosen.seed}`;
      }
      const picker = options.length > 1 ? `<select class="seed-picker" data-worker="${esc(worker.id)}" aria-label="${esc(worker.name)} seed">
        ${options.map(option => `<option value="${esc(option.id)}" ${selected === option.id ? "selected" : ""}>${esc(option.label)}</option>`).join("")}
      </select>` : "";
      const badge = chosen && !picker
        ? `<span class="seed-badge ${isLive(chosen) ? "live" : ""}">${esc(chosen.seed)} · ${isLive(chosen) ? "live" : "finished"}</span>` : "";
      const legend = chosen ? `<div class="legend">
        <span><i class="legend-line"></i>${esc(currentName(data))}</span>
        ${data.capabilities.baseline ? `<span><i class="legend-line ghost"></i>${esc(baselineName(data))} ghost</span>` : ""}
        ${data.capabilities.overrides ? `<span><i class="legend-pin"></i>Override</span>` : ""}
      </div>` : "";
      const body = chosen
        ? `${chartSvg(chosen, data, color, chartWidth, label)}${anteProgressHtml(chosen, data)}${statusHtml(chosen)}`
        : `<div class="clean">${remoteWorker ? "No finished local run yet" : "Idle"}</div>`;
      return `<section class="panel lane" data-worker="${esc(worker.id)}" style="--worker-color:${color};--plot-left:${plotLeft};--plot-right:${plotRight}">
        ${remote ? remoteBadgeHtml(remote, data) : ""}
        <div class="lane-header">
          <span class="worker-dot"></span>
          <span class="worker-name">${esc(worker.name)}</span>
          ${badge}${picker}${legend}
        </div>
        ${body}
      </section>`;
    }).join("");
    container.querySelectorAll(".seed-picker").forEach(select => {
      select.addEventListener("change", () => selectRun(select.dataset.worker, select.value));
    });
  }

  function renderAnomalies(data) {
    const events = (data.anomalies || []).slice().sort((left, right) =>
      (number(right.timestamp) || 0) - (number(left.timestamp) || 0)).slice(0, 40);
    byId("ticker").innerHTML = events.length ? events.map(event => {
      const source = `${event.worker || "queue"}${event.seed ? ` · ${event.seed}` : ""}`;
      const message = event.message || "";
      return `<div class="event ${esc(event.kind || "")}" title="${esc(message)}">
        <span class="event-time">${esc(event.time || "")}</span>
        <span class="event-worker">${esc(source)}</span>
        <span class="event-message">${esc(message)}</span>
      </div>`;
    }).join("") : `<div class="clean">No anomalies or web searches in the local logs.</div>`;
  }

  function render(data) {
    state.data = data;
    renderBatch(data);
    renderCards(data);
    renderSeeds(data);
    renderWorkers(data);
    renderAnomalies(data);
  }

  async function refresh() {
    if (document.activeElement?.classList?.contains("seed-picker") || state.refreshing) return;
    state.refreshing = true;
    const updated = byId("refresh");
    try {
      const response = await fetch("/api/data", { credentials: "same-origin", cache: "no-store" });
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      const data = await response.json();
      if (data.error) throw new Error(data.error);
      render(data);
      updated.classList.remove("error");
      updated.textContent = `Updated ${new Date(data.generated * 1000).toLocaleTimeString("et-EE", {
        timeZone: "Europe/Tallinn", hour: "2-digit", minute: "2-digit", second: "2-digit"
      })} · 10s`;
    } catch (error) {
      updated.classList.add("error");
      updated.textContent = `Refresh failed: ${error.message}`;
    } finally {
      state.refreshing = false;
    }
  }

  let resizeTimer;
  window.addEventListener("resize", () => {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(() => { if (state.data) renderWorkers(state.data); }, 100);
  });
  window.__benchDash = { refresh, get data() { return state.data; }, selections: state.selections };
  window.setInterval(refresh, REFRESH_MS);
  refresh();
})();
