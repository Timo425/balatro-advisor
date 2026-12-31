(() => {
  "use strict";

  const REFRESH_MS = 10000;
  const CHART_HEIGHT = 170;
  const CHART_MARGIN = { left: 50, right: 16, top: 24, bottom: 29 };
  const BLIND_SLOTS = 24;
  const BLIND_NAMES = ["Small Blind", "Big Blind", "Boss Blind"];
  const AUTO = "__auto__";
  // A lane's own line; each lane is named, so a fourth worker may repeat the first colour.
  const COLORS = ["#38bdf8", "#a78bfa", "#34d399"];
  // Saved runs: Bot is always the muted grey, each model keeps its own colour. Picked to stand apart from the
  // lane colours, the amber override pins, the grey and one another, also for a colour-blind reader.
  const BOT_COLOR = "#a7b4c8";
  const GHOST_COLORS = ["#e026a8", "#fdf0a0", "#7a5cff", "#e5431a"];
  const GHOST_DASHES = ["7 3", "2 3", "11 3 2 3", "4 4"];
  const OWN_COLOR = { Nano: 0, Sonnet: 1, Haiku: 2, Opus: 3 };
  const state = { data: null, selections: new Map(), refreshing: false, compare: null, ghosts: {} };
  const byId = id => document.getElementById(id);
  const finite = value => typeof value === "number" && Number.isFinite(value);
  const number = value => value === null || value === undefined || value === "" ? NaN : Number(value);
  const esc = value => String(value ?? "").replace(/[&<>"']/g, character => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"
  })[character]);
  const naturalCompare = (left, right) => String(left).localeCompare(String(right), undefined, { numeric: true });
  const shortSeed = seed => String(seed).match(/(\d+)$/)?.[1] || String(seed).slice(0, 4);
  // A batch over several decks says each seed's deck wherever it names the seed; one over a single deck says it once, on top.
  const deckName = cell => cell.deck ? String(cell.deck).charAt(0).toUpperCase() + String(cell.deck).slice(1).toLowerCase() : "";
  const severalDecks = data => new Set(data.cells.map(deckName)).size > 1;
  const seedName = (cell, data = state.data) => cell.seed + (data && deckName(cell) && severalDecks(data) ? ` · ${deckName(cell)}` : "");
  const isLive = cell => cell.state === "live";
  // A live seed that isn't moving: waiting for the plan's limit, or silent for longer than a move takes.
  const heldUp = cell => !isLive(cell) ? "" : cell.paused_until ? `Paused until ${cell.paused_until}`
    : cell.quiet_min ? `Nothing logged for ${cell.quiet_min} min` : "";
  const isFinished = cell => ["won", "lost", "failed"].includes(cell.state);
  const currentName = data => data.batch.current_name || (data.batch.kind === "llm" ? "LLM" : "New");

  // Choices are kept by the run's short name, so they outlive a newer run of the same player.
  const STORE = "benchDash.runs";
  try {
    const saved = JSON.parse(window.localStorage.getItem(STORE) || "{}");
    if (typeof saved.compare === "string") state.compare = saved.compare;
    if (saved.ghosts && typeof saved.ghosts === "object") Object.assign(state.ghosts, saved.ghosts);
  } catch (error) { /* a browser without storage starts from the defaults */ }

  function remember() {
    try {
      window.localStorage.setItem(STORE, JSON.stringify({ compare: state.compare, ghosts: state.ghosts }));
    } catch (error) { /* the choice still holds until the page is closed */ }
  }

  // The seed the reader picked in each lane, kept for the batch on show; what a lane shows by itself isn't kept.
  const PICKS = "benchDash.picks";
  // `seen`: the finished runs the reader has had open by their own pick; the others are "new" in their lane.
  let picks = { batch: null, lanes: {}, seen: [] };

  function restorePicks(batch) {
    if (picks.batch === batch) return;
    picks = { batch, lanes: {}, seen: [] };
    try {
      const saved = JSON.parse(window.localStorage.getItem(PICKS) || "{}");
      if (saved.batch === batch && saved.lanes && typeof saved.lanes === "object") {
        picks.lanes = saved.lanes;
        if (Array.isArray(saved.seen)) picks.seen = saved.seen;
      }
    } catch (error) { /* the lanes start on what they show by themselves */ }
    state.selections.clear();
    Object.entries(picks.lanes).forEach(([worker, selected]) => state.selections.set(worker, selected));
  }

  function pick(workerId, selected) {
    state.selections.set(workerId, selected);
    picks.lanes[workerId] = selected;
    keepPicks();
  }

  function keepPicks() {
    try {
      window.localStorage.setItem(PICKS, JSON.stringify(picks));
    } catch (error) { /* the pick still holds until the page is closed */ }
  }

  const runId = cell => cell.run_id || cell.key;

  function markSeen(cell) {
    if (picks.seen.includes(runId(cell))) return;
    picks.seen.push(runId(cell));
    keepPicks();
  }

  const comparedRun = data => data.runs.find(run => run.name === state.compare) || data.runs[0] || null;
  const savedCell = (cell, run) => (run && cell.runs?.[run.label]) || null;
  const ghostOn = run => Boolean(state.ghosts[run.name] ?? run.kind === "bot");

  function runStyles(data) {
    const styles = new Map(), taken = new Set();
    const place = (run, slot) => {
      taken.add(slot);
      styles.set(run.label, { color: GHOST_COLORS[slot % GHOST_COLORS.length],
        dash: GHOST_DASHES[(slot + Math.floor(slot / GHOST_COLORS.length)) % GHOST_DASHES.length] });
    };
    const bots = data.runs.filter(run => run.kind === "bot");
    bots.forEach((run, index) => styles.set(run.label, { color: BOT_COLOR, dash: index ? "3 3" : "" }));
    const models = data.runs.filter(run => run.kind !== "bot").sort((left, right) => naturalCompare(left.label, right.label));
    const homeless = models.filter(run => {
      const own = OWN_COLOR[run.name.split(" ")[0]];  // "Nano high" is still a Nano
      if (own === undefined || taken.has(own)) return true;
      place(run, own);
      return false;
    });
    homeless.forEach(run => {
      let slot = 0;
      while (taken.has(slot)) slot += 1;
      place(run, slot);
    });
    return styles;
  }

  function runResult(saved) {
    if (!saved) return "no saved run";
    return `${saved.won ? "Won" : "Lost"} at Ante ${saved.ante ?? "?"}`;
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

  // " · 28 Dec 02:22" on the reader's clock: when the run itself ended, which can be hours before its files came home.
  function finishedWhen(cell) {
    const seconds = Number(cell.record?.time) || 0;
    if (!seconds) return "";
    const date = new Date(seconds * 1000);
    return ` · ${date.toLocaleDateString("en-GB", { day: "numeric", month: "short" })} ${
      date.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" })}`;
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
    const run = comparedRun(data);
    byId("board-note").textContent = `${data.cells.length} seeds`;
    byId("seed-legend").textContent = run
      ? `blue outline: live · green ${currentName(data)} did better · red ${run.name} did better · amber tie` : "blue outline: live";
  }

  function renderCompare(data) {
    const select = byId("compare"), run = comparedRun(data);
    byId("compare-field").hidden = !run;
    if (!run) return;
    const options = data.runs.map(item =>
      `<option value="${esc(item.name)}">${esc(`${item.name} · ${item.wins}/${item.done} wins${item.commit ? ` · ${item.commit}` : ""}`)}</option>`).join("");
    // Rebuilding the list would close it under the player's pointer; do so only when a run came or went.
    if (select.dataset.options !== options) {
      select.innerHTML = options;
      select.dataset.options = options;
    }
    if (select.value !== run.name) select.value = run.name;
    select.title = run.label;
  }

  function chooseCompare(name) {
    state.compare = name;
    remember();
    if (state.data) render(state.data);
  }

  function toggleGhost(name) {
    const run = state.data?.runs.find(item => item.name === name);
    if (!run) return;
    state.ghosts[name] = !ghostOn(run);
    remember();
    if (state.data) renderWorkers(state.data);
  }

  function renderCards(data) {
    const root = byId("score");
    const run = comparedRun(data);
    const cards = data.cards.flatMap(card => card.id === "current" && run
      ? [{ ...card, tooltip: run.same_seeds }, ...run.cards] : [card]);
    root.style.setProperty("--card-count", Math.max(1, cards.length));
    root.innerHTML = cards.map(card => `<div class="score-card${card.id === "colab" ? " colab" : ""}${card.tooltip ? " has-tooltip" : ""}" title="${esc(card.tooltip || card.detail || "")}">
      <span class="label">${esc(card.label)}</span>
      <span class="value">${esc(card.value)}</span>
      <span class="detail">${esc(card.detail)}</span>
    </div>`).join("");
  }

  function cellTitle(cell, data) {
    const status = cell.status || {};
    const worker = data.workers.find(candidate => candidate.id === cell.worker);
    let ownDetail = cell.retry ? `Queued · retry ${cell.retry}` : "Queued";
    if (cell.state === "won" || cell.state === "lost") {
      ownDetail = `${cell.state === "won" ? "Won" : "Lost"} at Ante ${cell.ante ?? "?"}${cell.minutes ? ` · ${cell.minutes} min` : ""}`;
    } else if (isLive(cell)) {
      ownDetail = `Live${status.ante ? ` at Ante ${status.ante}` : ""} · ${status.phase || "remote status only"}${heldUp(cell) ? `\n${heldUp(cell)}` : ""}`;
    } else if (cell.state === "failed") {
      ownDetail = `Failed after ${cell.retry} tries`;
    }
    const overrides = status.decisions === null || status.decisions === undefined
      ? "unavailable" : `${status.overrides ?? "?"}/${status.decisions}`;
    const run = comparedRun(data), saved = savedCell(cell, run);
    const why = { W: "won the run", deeper: "got deeper" }[saved?.comparison_kind];
    const comparison = !saved?.comparison ? "not played yet" : saved.comparison === "tie" ? "tie"
      : `${saved.comparison === "current" ? currentName(data) : run.name}${why ? ` · ${why}` : ""}`;
    const remoteWorker = worker?.kind === "remote";
    const action = !cell.worker ? "" : isFinished(cell) ? "Click to inspect finished run" :
      isLive(cell) ? (remoteWorker ? "Click for Auto · latest finished" : "Click for live view") : "";
    return [`${cell.seed}${cell.deck ? ` · ${deckName(cell)} Deck` : ""}`, `${currentName(data)}: ${ownDetail}`,
      ...data.runs.map(item => {
        const other = savedCell(cell, item);
        return `${item.name}: ${runResult(other)}${other?.minutes ? ` · ${other.minutes} min` : ""}`;
      }),
      `Overrides/decisions: ${overrides}`, `Retries: ${cell.retry}`, run ? `Head-to-head with ${run.name}: ${comparison}` : "",
      `Worker: ${worker?.name || "queue"}`, action].filter(Boolean).join("\n");
  }

  function renderSeeds(data) {
    const strip = byId("seed-strip");
    const cells = data.cells.slice().sort((left, right) =>
      naturalCompare(left.seed, right.seed) || naturalCompare(left.worker || "", right.worker || "") || naturalCompare(left.key, right.key));
    const tile = cell => {
      let status = "·";
      if (cell.state === "won") status = "W";
      else if (cell.state === "lost") status = `L${cell.ante ?? ""}`;
      else if (isLive(cell)) status = `${heldUp(cell) ? "⏸ " : ""}A${cell.status?.ante ?? cell.ante ?? lastAnte(cell) ?? "?"}`;
      else if (cell.state === "failed") status = "X";
      else if (cell.retry) status = `R${cell.retry}`;
      const comparison = savedCell(cell, comparedRun(data))?.comparison;
      const pointClass = { current: "point-n", other: "point-b", tie: "tie" }[comparison] || "";
      const clickable = Boolean(cell.worker && (isLive(cell) || isFinished(cell)) && data.workers.some(worker => worker.id === cell.worker));
      const title = cellTitle(cell, data);
      return `<div class="seed-tile ${esc(cell.state)}${cell.remote_live ? " remote" : ""}${heldUp(cell) ? " held-up" : ""} ${pointClass}${clickable ? " clickable" : ""}"
        data-key="${esc(cell.key)}" title="${esc(title)}" aria-label="${esc(title)}" ${clickable ? 'role="button" tabindex="0"' : ""}>
        <span class="tile-number">${esc(shortSeed(cell.seed))}</span>
        <span class="tile-status">${esc(status)}</span>
      </div>`;
    };
    const decks = severalDecks(data) ? [...new Set(cells.map(deckName))] : [];
    strip.classList.toggle("by-deck", decks.length > 0);
    strip.innerHTML = decks.length ? decks.map(deck => `<div class="deck-group">
        <span class="deck-name">${esc(deck || "?")}</span>
        <div class="deck-tiles">${cells.filter(cell => deckName(cell) === deck).map(tile).join("")}</div>
      </div>`).join("") : cells.map(tile).join("");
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
    pick(cell.worker, selected);
    renderWorkers(state.data);
    if (scroll) scrollToWorker(cell.worker);
  }

  function selectRun(workerId, selected) {
    if (!state.data) return;
    pick(workerId, selected);
    renderWorkers(state.data);
  }

  function remoteBadgeHtml(cell, data) {
    const age = cell.heartbeat_age === null || cell.heartbeat_age === undefined ? null : Math.max(0, cell.heartbeat_age);
    const heartbeat = age === null ? "heartbeat ?" : `heartbeat ${age}s`;
    const saved = data.runs.map(run => `${run.name} ${runResult(savedCell(cell, run))}`).join(" · ");
    const title = `${cell.seed}${saved ? ` · ${saved}` : ""}\nActive log content is remote; finished charts use local runs.`;
    return `<div class="remote-badge" title="${esc(title)}">
      <strong>${esc(seedName(cell))} · remote live</strong>
      <span>${esc(heartbeat)}</span>
      <span>${esc(formatBytes(cell.remote_mark))}</span>
    </div>`;
  }

  function anteProgressHtml(cell, data) {
    const progress = cell.ante_progress || { slots: {}, won: false };
    const slots = progress.slots || {};
    const run = comparedRun(data), saved = savedCell(cell, run), mark = saved?.mark || null;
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
        const tooltip = `${run.name} · A${markAnte} · ${blind}\n${result}`;
        const edgeClass = left >= 100 ? " edge-end" : left <= 0 ? " edge-start" : "";
        tick = `<span class="bot-tick${edgeClass}" data-bot-slot="${slot}" style="left:${left.toFixed(2)}%" title="${esc(tooltip)}"></span>`;
      }
      return `<div class="ante-segment" data-ante="${ante}">${tick}<div class="ante-thirds">${thirds}</div></div>`;
    }).join("");
    const ownState = progress.won ? "full 8-Ante clear" : isFinished(cell)
      ? `ended at A${cell.status?.ante ?? "?"}` : `live at A${cell.status?.ante ?? "?"}`;
    const summary = `${cell.seed} · ${ownState}${saved ? ` · ${run.name}: ${runResult(saved)}` : ""}`;
    return `<div class="ante-progress${progress.won ? " won" : ""}" role="img" aria-label="${esc(summary)}" title="${esc(summary)}">${segments}</div>`;
  }

  // The saved lines switched on for this seed, and the one measure every line on the chart is drawn in.
  function chartLines(cell, data) {
    const own = (cell.progress?.points || []).map(point => ({ ...point, x: number(point.x) }));
    const ghosts = data.runs.filter(ghostOn).map(run => {
      const ghost = savedCell(cell, run)?.ghost;
      return { run, source: ghost?.source, points: (ghost?.points || []).map(([x, win, ratio]) => ({ x, win, ratio })) };
    }).filter(ghost => ghost.points.length);
    const has = (points, key) => points.some(point => finite(point[key]));
    const logged = points => has(points, "win") || has(points, "ratio");
    const lines = [own, ...ghosts.map(ghost => ghost.points)].filter(logged);
    const key = lines.every(points => has(points, "win")) ? "win"
      : lines.every(points => has(points, "ratio")) ? "ratio"
        : has(own, "win") || !logged(own) ? "win" : "ratio";
    const draw = points => points.map(point => ({ ...point, px: point.x, py: finite(point[key]) ? point[key] : NaN }))
      .filter(point => finite(point.px)).sort((left, right) => left.px - right.px);
    return { key, points: draw(own),
      ghosts: ghosts.map(ghost => ({ ...ghost, points: draw(ghost.points) })).filter(ghost => has(ghost.points, "py")) };
  }

  function chartSvg(cell, data, color, width, label) {
    const height = CHART_HEIGHT;
    const margin = CHART_MARGIN;
    const plotWidth = width - margin.left - margin.right;
    const plotHeight = height - margin.top - margin.bottom;
    const progress = cell.progress || { points: [] };
    const capabilities = data.capabilities || {};
    const lines = chartLines(cell, data), points = lines.points, styles = runStyles(data);
    const validPoints = points.filter(point => finite(point.py));
    const ghosts = lines.ghosts.map(ghost => ({ ...ghost, valid: ghost.points.filter(point => finite(point.py)) }));
    const scoreMetric = lines.key === "ratio";
    const metric = !validPoints.length && !ghosts.length ? "no logged projection"
      : scoreMetric ? "projected score / target" : "advisor win chance";
    const values = [validPoints, ...ghosts.map(ghost => ghost.valid)].flat().map(point => point.py);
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
    ghosts.forEach(ghost => sourceNotes.push(`${ghost.run.name} ghost · ${ghost.source || "saved run"}`));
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
    ghosts.forEach(ghost => {
      const style = styles.get(ghost.run.label);
      const kind = ghost.run.kind === "bot" ? " bot" : "";
      const look = `data-run="${esc(ghost.run.name)}" style="--ghost-color:${style.color}"`;
      const tooltip = `<title>${esc(`${ghost.run.name} ghost · ${runResult(savedCell(cell, ghost.run))}`)}</title>`;
      if (ghost.valid.length > 1) {
        const line = path(ghost.points);
        svg += `<path class="ghost-line${kind}" ${look} stroke-dasharray="${style.dash || "none"}" d="${line}"></path>`;
        svg += `<path class="ghost-hit" d="${line}">${tooltip}</path>`;
      } else {
        svg += `<circle class="ghost-point${kind}" ${look} cx="${x(ghost.valid[0].px)}" cy="${y(ghost.valid[0].py)}" r="3">${tooltip}</circle>`;
      }
    });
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
      : cell.state === "failed" ? "Failed" : isLive(cell) ? heldUp(cell) || "Live" : cell.state;
    return `<div class="status-bar">${[
      statusItem("Ante / blind", location), statusItem("Score / hands", score), statusItem("Money", money(status.money)),
      statusItem("Jokers", jokers, "jokers"), statusItem("Ov / decisions", overrides), statusItem("Result", result, heldUp(cell) ? "held-up" : "")
    ].join("")}</div>`;
  }

  function ghostToggles(cell, data, workerId) {
    const styles = runStyles(data);
    return data.runs.map(run => {
      const on = ghostOn(run), style = styles.get(run.label), saved = savedCell(cell, run);
      const drawn = Boolean(saved?.ghost?.points?.length);
      const title = `${run.name} ghost: ${run.label}\n${cell.seed}: ${runResult(saved)}${drawn ? "" : " · no line logged"}\nClick to ${on ? "hide" : "show"}`;
      return `<button type="button" class="ghost-toggle${drawn ? "" : " missing"}" data-run="${esc(run.name)}" data-worker="${esc(workerId)}" aria-pressed="${on}" title="${esc(title)}">
        <svg class="legend-ghost" viewBox="0 0 22 6" aria-hidden="true"><line x1="0" x2="22" y1="3" y2="3" stroke="${style.color}" stroke-width="2" stroke-dasharray="${style.dash || "none"}"></line></svg>${esc(run.name)} ghost</button>`;
    }).join("");
  }

  function renderWorkers(data) {
    const container = byId("lanes");
    const focused = document.activeElement?.classList?.contains("ghost-toggle") ? { ...document.activeElement.dataset } : null;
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
        ...(autoAvailable ? [{ id: AUTO, label: finished.length ? `Auto · latest (${seedName(finished[0], data)}${finishedWhen(finished[0])})` : "Auto · latest finished" }] : []),
        ...(!remoteWorker ? localLive.map(cell => ({ id: cell.key, label: `${seedName(cell, data)} · live` })) : []),
        ...finished.map(cell => ({ id: cell.key, label: `${seedName(cell, data)}${finishedWhen(cell)}`, cell }))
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
      if (chosen && !autoSelected && isFinished(chosen) && picks.lanes[worker.id] === chosen.key) markSeen(chosen);
      const unseen = finished.filter(cell => cell !== chosen && !picks.seen.includes(runId(cell)));
      let label = null;
      if (chosen) {
        if (autoSelected) label = `Showing last finished: ${seedName(chosen, data)}`;
        else if (liveSelected) label = `${heldUp(chosen) || "Live"} · ${seedName(chosen, data)}`;
        else if (remoteWorker) label = `Pinned finished: ${seedName(chosen, data)}`;
        else label = `Showing finished: ${seedName(chosen, data)}`;
      }
      const picker = options.length > 1 ? `<select class="seed-picker" data-worker="${esc(worker.id)}" aria-label="${esc(worker.name)} seed">
        ${options.map(option => `<option value="${esc(option.id)}" ${selected === option.id ? "selected" : ""}>${option.cell && unseen.includes(option.cell) ? "● " : ""}${esc(option.label)}</option>`).join("")}
      </select>` : "";
      const next = unseen[unseen.length - 1];
      const news = next ? `<button type="button" class="new-seeds" data-worker="${esc(worker.id)}" data-key="${esc(next.key)}"
        title="${esc(`Finished, not opened yet: ${unseen.map(cell => cell.seed).reverse().join(", ")}\nClick to open ${next.seed}`)}">${unseen.length} new</button>` : "";
      const badge = chosen && !picker
        ? `<span class="seed-badge ${isLive(chosen) ? "live" : ""}">${esc(seedName(chosen, data))} · ${isLive(chosen) ? "live" : `finished${finishedWhen(chosen)}`}</span>` : "";
      const legend = chosen ? `<div class="legend">
        <span><i class="legend-line"></i>${esc(currentName(data))}</span>
        ${ghostToggles(chosen, data, worker.id)}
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
          ${badge}${picker}${news}${legend}
        </div>
        ${body}
      </section>`;
    }).join("");
    container.querySelectorAll(".seed-picker").forEach(select => {
      select.addEventListener("change", () => selectRun(select.dataset.worker, select.value));
    });
    container.querySelectorAll(".new-seeds").forEach(button => {
      button.addEventListener("click", () => selectRun(button.dataset.worker, button.dataset.key));
    });
    container.querySelectorAll(".ghost-toggle").forEach(button => {
      button.addEventListener("click", () => toggleGhost(button.dataset.run));
      // The lanes are drawn anew at each refresh; a keyboard user stays on the same button.
      if (focused && button.dataset.run === focused.run && button.dataset.worker === focused.worker) button.focus();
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
    restorePicks(data.batch.label);
    renderBatch(data);
    renderCompare(data);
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
  byId("compare").addEventListener("change", event => chooseCompare(event.target.value));
  window.__benchDash = { refresh, chooseCompare, toggleGhost, get data() { return state.data; }, selections: state.selections };
  window.setInterval(refresh, REFRESH_MS);
  refresh();
})();
