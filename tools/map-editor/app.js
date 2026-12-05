/* Canvas UI for the 2D Map3d editor. */
// Exceeds 300 lines: one mutable canvas editor state; splitting it would duplicate interaction state.

(function () {
  const M = window.MapModel;
  const canvas = document.getElementById("canvas");
  const ctx = canvas.getContext("2d");
  const status = document.getElementById("status");
  const cursor = document.getElementById("cursor");
  const selection = document.getElementById("selection");
  const validation = document.getElementById("validation");
  const state = {
    map: M.emptyMap(),
    point: { x: 0, z: 0 },
    tool: "select",
    selected: null,
    grid: 0.5,
    snap: true,
    wallHeight: 4,
    symmetry: "none",
    view: { x: 0, z: 0, scale: 20 },
    drag: null,
    history: [],
    future: [],
  };

  function snap(value) {
    return state.snap ? Math.round(value / state.grid) * state.grid : value;
  }
  function clone(value) { return M.clone(value); }
  function snapshot() {
    return { map: clone(state.map), point: { ...state.point } };
  }
  function restore(item) {
    state.map = item.map;
    state.point = item.point || state.point;
  }
  function pushHistory() {
    state.history.push(snapshot());
    if (state.history.length > 80) state.history.shift();
    state.future = [];
  }
  function apply() {
    const errors = M.validate(state.map);
    validation.textContent = errors.join("\n");
    status.textContent = errors.length ? `${errors.length} validation error(s)` : "ok";
    status.style.color = errors.length ? "#ffb454" : "#8bd49c";
    renderSelection();
    draw();
  }
  function resize() {
    const dpr = window.devicePixelRatio || 1;
    canvas.width = Math.max(1, Math.floor(canvas.clientWidth * dpr));
    canvas.height = Math.max(1, Math.floor(canvas.clientHeight * dpr));
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    draw();
  }
  function toWorld(sx, sy) {
    const rect = canvas.getBoundingClientRect();
    return [
      state.view.x + (sx - rect.left - rect.width / 2) / state.view.scale,
      state.view.z - (sy - rect.top - rect.height / 2) / state.view.scale,
    ];
  }
  function toScreen(x, z) {
    const rect = canvas.getBoundingClientRect();
    return [
      rect.width / 2 + (x - state.view.x) * state.view.scale,
      rect.height / 2 - (z - state.view.z) * state.view.scale,
    ];
  }
  function niceStep(minMeters) {
    for (const value of [0.5, 1, 2, 5, 10, 20, 50, 100, 200]) {
      if (value >= minMeters) return value;
    }
    return 500;
  }
  function draw() {
    const rect = canvas.getBoundingClientRect();
    ctx.clearRect(0, 0, rect.width, rect.height);
    ctx.fillStyle = "#0b0e12";
    ctx.fillRect(0, 0, rect.width, rect.height);
    const step = state.grid * Math.max(1, Math.round(20 / state.view.scale));
    const min = toWorld(rect.left, rect.bottom);
    const max = toWorld(rect.right, rect.top);
    const major = niceStep(90 / state.view.scale);
    ctx.lineWidth = 1;
    for (let x = Math.floor(min[0] / step) * step; x <= max[0]; x += step) {
      const a = toScreen(x, min[1]);
      const b = toScreen(x, max[1]);
      ctx.strokeStyle = Math.abs(x / major - Math.round(x / major)) < 1e-6 ? "#27343f" : "#1c2530";
      ctx.beginPath(); ctx.moveTo(a[0], a[1]); ctx.lineTo(b[0], b[1]); ctx.stroke();
    }
    for (let z = Math.floor(min[1] / step) * step; z <= max[1]; z += step) {
      const a = toScreen(min[0], z);
      const b = toScreen(max[0], z);
      ctx.strokeStyle = Math.abs(z / major - Math.round(z / major)) < 1e-6 ? "#27343f" : "#1c2530";
      ctx.beginPath(); ctx.moveTo(a[0], a[1]); ctx.lineTo(b[0], b[1]); ctx.stroke();
    }
    ctx.fillStyle = "#7f8b9c";
    ctx.font = "10px system-ui";
    ctx.textAlign = "left";
    for (let x = Math.ceil(min[0] / major) * major; x <= max[0]; x += major) {
      const p = toScreen(x, min[1]);
      ctx.fillText(`${x.toFixed(0)}m`, p[0] + 2, 12);
    }
    for (let z = Math.ceil(min[1] / major) * major; z <= max[1]; z += major) {
      const p = toScreen(min[0], z);
      ctx.fillText(`${z.toFixed(0)}m`, 3, p[1] - 2);
    }
    for (const [index, wall] of state.map.walls.entries()) {
      const a = toScreen(wall.min[0], wall.max[2]);
      const b = toScreen(wall.max[0], wall.min[2]);
      const selected = state.selected?.kind === "wall" && state.selected.index === index;
      ctx.fillStyle = selected ? "#315b78" : "#33404f";
      ctx.strokeStyle = selected ? "#7ec8ff" : "#66758a";
      ctx.fillRect(a[0], a[1], b[0] - a[0], b[1] - a[1]);
      ctx.strokeRect(a[0], a[1], b[0] - a[0], b[1] - a[1]);
    }
    const symmetryCenter = mapCenter();
    const center = toScreen(symmetryCenter.x, symmetryCenter.z);
    ctx.strokeStyle = "rgba(139,212,156,0.28)";
    ctx.setLineDash([5, 5]);
    ctx.beginPath(); ctx.moveTo(center[0], 0); ctx.lineTo(center[0], rect.height); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(0, center[1]); ctx.lineTo(rect.width, center[1]); ctx.stroke();
    ctx.setLineDash([]);
    const point = toScreen(state.point.x, state.point.z);
    ctx.strokeStyle = "#8bd49c";
    ctx.lineWidth = 2;
    ctx.beginPath(); ctx.arc(point[0], point[1], 9, 0, Math.PI * 2); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(point[0] - 14, point[1]); ctx.lineTo(point[0] + 14, point[1]); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(point[0], point[1] - 14); ctx.lineTo(point[0], point[1] + 14); ctx.stroke();
    for (const [index, spawn] of state.map.spawns.entries()) {
      const p = toScreen(spawn.pos[0], spawn.pos[2]);
      const selected = state.selected?.kind === "spawn" && state.selected.index === index;
      ctx.fillStyle = spawn.team === 0 ? "#4da6ff" : "#ff7350";
      ctx.beginPath(); ctx.arc(p[0], p[1], selected ? 9 : 7, 0, Math.PI * 2); ctx.fill();
      ctx.fillStyle = "#fff"; ctx.font = "11px system-ui"; ctx.textAlign = "center";
      ctx.fillText(`${spawn.team}/${spawn.slot}`, p[0], p[1] - 12);
    }
    if (state.drag?.preview) {
      const p = state.drag.preview;
      const a = toScreen(p.min[0], p.max[2]);
      const b = toScreen(p.max[0], p.min[2]);
      ctx.strokeStyle = "#ffcf70"; ctx.lineWidth = 2; ctx.strokeRect(a[0], a[1], b[0] - a[0], b[1] - a[1]);
    }
    const meters = niceStep(100 / state.view.scale);
    const bar = meters * state.view.scale;
    const bx = 14, by = rect.height - 18;
    ctx.fillStyle = "rgba(8,12,18,0.82)";
    ctx.fillRect(bx - 5, by - 17, Math.max(bar + 70, 140), 24);
    ctx.strokeStyle = "#8ec5ff";
    ctx.lineWidth = 2;
    ctx.beginPath(); ctx.moveTo(bx, by); ctx.lineTo(bx + bar, by); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(bx, by - 4); ctx.lineTo(bx, by + 4); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(bx + bar, by - 4); ctx.lineTo(bx + bar, by + 4); ctx.stroke();
    ctx.fillStyle = "#cfe7ff"; ctx.font = "11px system-ui"; ctx.textAlign = "left";
    ctx.fillText(`${meters} m`, bx + bar + 7, by + 4);
    ctx.fillStyle = "#7f8b9c";
    ctx.textAlign = "right";
    ctx.fillText(`${state.view.scale.toFixed(0)} px/m`, rect.width - 10, 13);
    const box = M.bounds(state.map);
    if (box) {
      ctx.fillText(
        `${(box[2] - box[0]).toFixed(1)} × ${(box[3] - box[1]).toFixed(1)} m`,
        rect.width - 10,
        27
      );
    }
  }


  function hitTest(x, z) {
    for (let i = state.map.spawns.length - 1; i >= 0; i--) {
      const p = state.map.spawns[i].pos;
      if (Math.hypot(p[0] - x, p[2] - z) < 0.7 / Math.max(0.2, state.view.scale / 20)) return { kind: "spawn", index: i };
    }
    for (let i = state.map.walls.length - 1; i >= 0; i--) {
      const w = state.map.walls[i];
      if (x >= w.min[0] && x <= w.max[0] && z >= w.min[2] && z <= w.max[2]) return { kind: "wall", index: i };
    }
    return null;
  }
  function axes() {
    return [state.symmetry === "x" || state.symmetry === "xz", state.symmetry === "z" || state.symmetry === "xz"];
  }
  function mapCenter() {
    const box = M.bounds(state.map);
    return box ? { x: (box[0] + box[2]) / 2, z: (box[1] + box[3]) / 2 } : { x: 0, z: 0 };
  }
  function nextSlot(team) {
    const used = new Set(state.map.spawns.filter((s) => s.team === team).map((s) => s.slot));
    let slot = 0; while (used.has(slot)) slot++;
    return slot;
  }
  function appendWalls(walls) {
    const existing = new Set(state.map.walls.map((item) => JSON.stringify(item)));
    for (const item of walls) {
      const key = JSON.stringify(item);
      if (!existing.has(key)) {
        state.map.walls.push(item);
        existing.add(key);
      }
    }
  }
  function addSpawn(team, x, z) {
    pushHistory();
    state.map.spawns.push({ team, slot: nextSlot(team), pos: [x, state.map.floor_y, z], yaw: team === 0 ? 0 : 180, pitch: 0 });
    const index = state.map.spawns.length - 1;
    const [mirrorX, mirrorZ] = axes();
    if (mirrorX || mirrorZ) {
      state.map.spawns = M.mirrorSpawns(state.map.spawns, mirrorX, mirrorZ, mapCenter());
    }
    state.selected = { kind: "spawn", index };
    apply();
  }
  function pointerDown(event) {
    const [x, z] = toWorld(event.clientX, event.clientY);
    if (event.button === 1 || event.button === 2 || (event.button === 0 && event.shiftKey)) {
      state.drag = { pan: true, x: event.clientX, z: event.clientY };
      return;
    }
    if (state.tool === "wall" || state.tool === "boundary") {
      const sx = snap(x), sz = snap(z);
      state.drag = { [state.tool === "wall" ? "wallStart" : "boundaryStart"]: [sx, sz], preview: null };
      return;
    }
    if (state.tool === "spawn0" || state.tool === "spawn1") {
      addSpawn(state.tool === "spawn1" ? 1 : 0, snap(x), snap(z));
      return;
    }
    if (state.tool === "point") {
      pushHistory();
      state.point = { x: snap(x), z: snap(z) };
      apply();
      return;
    }
    const hit = hitTest(x, z);
    state.selected = hit;
    if (hit) state.drag = { move: hit, before: snapshot(), last: [x, z] };
    apply();
  }
  function pointerMove(event) {
    const [x, z] = toWorld(event.clientX, event.clientY);
    cursor.textContent = `x ${x.toFixed(2)}  z ${z.toFixed(2)} m`;
    if (state.drag?.pan) {
      state.view.x -= (event.clientX - state.drag.x) / state.view.scale;
      state.view.z += (event.clientY - state.drag.z) / state.view.scale;
      state.drag.x = event.clientX; state.drag.z = event.clientY;
      draw(); return;
    }
    if (state.drag?.wallStart || state.drag?.boundaryStart) {
      const [sx, sz] = state.drag.wallStart || state.drag.boundaryStart;
      const ex = snap(x), ez = snap(z);
      state.drag.preview = {
        min: [Math.min(sx, ex), state.map.floor_y, Math.min(sz, ez)],
        max: [Math.max(sx, ex), state.map.floor_y + state.wallHeight, Math.max(sz, ez)],
      };
      draw(); return;
    }
    if (state.drag?.move) {
      const hit = state.drag.move;
      const dx = snap(x) - snap(state.drag.last[0]);
      const dz = snap(z) - snap(state.drag.last[1]);
      if (hit.kind === "wall") {
        const w = state.map.walls[hit.index];
        w.min[0] += dx; w.max[0] += dx; w.min[2] += dz; w.max[2] += dz;
      } else {
        const s = state.map.spawns[hit.index];
        s.pos[0] += dx; s.pos[2] += dz;
      }
      state.drag.last = [x, z];
      apply(); return;
    }
  }
  function boundaryWalls(preview) {
    const t = 0.25;
    const y0 = preview.min[1], y1 = preview.max[1];
    const x0 = preview.min[0], x1 = preview.max[0];
    const z0 = preview.min[2], z1 = preview.max[2];
    return [
      { min: [x0, y0, z0], max: [x0 + t, y1, z1] },
      { min: [x1 - t, y0, z0], max: [x1, y1, z1] },
      { min: [x0, y0, z0], max: [x1, y1, z0 + t] },
      { min: [x0, y0, z1 - t], max: [x1, y1, z1] },
    ];
  }
  function pointerUp() {
    if ((state.drag?.wallStart || state.drag?.boundaryStart) && state.drag.preview) {
      const preview = state.drag.preview;
      if (preview.max[0] - preview.min[0] >= state.grid * 0.5 && preview.max[2] - preview.min[2] >= state.grid * 0.5) {
        pushHistory();
        if (state.drag.boundaryStart) {
          appendWalls(boundaryWalls(preview));
          state.point = { x: (preview.min[0] + preview.max[0]) / 2, z: (preview.min[2] + preview.max[2]) / 2 };
          state.selected = null;
        } else {
          const [mirrorX, mirrorZ] = axes();
          const variants = M.mirrorWalls([preview], mirrorX, mirrorZ, mapCenter());
          appendWalls(variants);
          state.selected = { kind: "wall", index: state.map.walls.findIndex((item) => JSON.stringify(item) === JSON.stringify(preview)) };
        }
      }
    }
    if (state.drag?.move && JSON.stringify(state.drag.before.map) !== JSON.stringify(state.map)) {
      state.history.push(state.drag.before); state.future = [];
    }
    state.drag = null; apply();
  }
  function numberField(label, value, onChange, step = "0.1") {
    const row = document.createElement("label");
    row.textContent = label;
    const input = document.createElement("input");
    input.type = "number"; input.step = step; input.value = Number(value).toFixed(2);
    input.onchange = () => { pushHistory(); onChange(Number(input.value)); apply(); };
    row.appendChild(input);
    return row;
  }
  function renderSelection() {
    selection.innerHTML = "";
    if (!state.selected) return;
    const item = state.selected.kind === "wall"
      ? state.map.walls[state.selected.index]
      : state.map.spawns[state.selected.index];
    if (!item) { state.selected = null; return; }
    if (state.selected.kind === "wall") {
      ["min", "max"].forEach((key) => ["x", "y", "z"].forEach((axis, i) => {
        selection.appendChild(numberField(`${key}.${axis}`, item[key][i], (value) => { item[key][i] = value; }));
      }));
      const size = document.createElement("div");
      size.className = "hint";
      size.textContent = `size ${(item.max[0] - item.min[0]).toFixed(2)} × ${(item.max[2] - item.min[2]).toFixed(2)} × ${(item.max[1] - item.min[1]).toFixed(2)} m`;
      selection.appendChild(size);
    } else {
      selection.appendChild(numberField("team", item.team, (value) => { item.team = value === 1 ? 1 : 0; }, "1"));
      selection.appendChild(numberField("slot", item.slot, (value) => { item.slot = Math.max(0, Math.floor(value)); }, "1"));
      selection.appendChild(numberField("x", item.pos[0], (value) => { item.pos[0] = value; }));
      selection.appendChild(numberField("z", item.pos[2], (value) => { item.pos[2] = value; }));
      selection.appendChild(numberField("yaw", item.yaw, (value) => { item.yaw = value; }));
      selection.appendChild(numberField("pitch", item.pitch, (value) => { item.pitch = value; }));
    }
  }
  function download(name, data) {
    const blob = new Blob([JSON.stringify(data, null, 2) + "\n"], { type: "application/json" });
    const link = document.createElement("a");
    link.href = URL.createObjectURL(blob); link.download = name; link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  }
  function fit() {
    const box = M.bounds(state.map);
    if (!box) { state.view = { x: 0, z: 0, scale: 20 }; draw(); return; }
    state.view.x = (box[0] + box[2]) / 2;
    state.view.z = (box[1] + box[3]) / 2;
    const rect = canvas.getBoundingClientRect();
    state.view.scale = Math.max(2, Math.min(rect.width / (box[2] - box[0] + 1), rect.height / (box[3] - box[1] + 1)) * 0.8);
    draw();
  }
  function bind(id, key, transform = Number) {
    const input = document.getElementById(id);
    input.value = state.map[key];
    input.onchange = () => { pushHistory(); state.map[key] = transform(input.value); apply(); };
  }
  bind("map-name", "name", String);
  bind("floor-y", "floor_y", Number);
  document.getElementById("grid").onchange = (event) => {
    state.grid = Math.max(0.1, Number(event.target.value) || 0.5); draw();
  };
  document.getElementById("wall-height").onchange = (event) => {
    state.wallHeight = Math.max(0.1, Number(event.target.value) || 4);
  };
  document.getElementById("snap").onchange = (event) => { state.snap = event.target.checked; };
  document.querySelectorAll("[data-tool]").forEach((button) => {
    button.onclick = () => {
      state.tool = button.dataset.tool;
      document.querySelectorAll("[data-tool]").forEach((item) => item.classList.toggle("active", item === button));
    };
  });
  document.getElementById("symmetry").onchange = (event) => { state.symmetry = event.target.value; };
  document.getElementById("symmetrize").onclick = () => {
    const [mirrorX, mirrorZ] = axes();
    if (!mirrorX && !mirrorZ) return;
    const center = mapCenter();
    const walls = M.mirrorWalls(state.map.walls, mirrorX, mirrorZ, center);
    const spawns = M.mirrorSpawns(state.map.spawns, mirrorX, mirrorZ, center);
    if (JSON.stringify(walls) !== JSON.stringify(state.map.walls) || JSON.stringify(spawns) !== JSON.stringify(state.map.spawns)) {
      pushHistory(); state.map.walls = walls; state.map.spawns = spawns; state.selected = null; apply();
    }
  };
  document.getElementById("fit").onclick = fit;
  document.getElementById("delete").onclick = () => {
    if (!state.selected) return;
    pushHistory();
    if (state.selected.kind === "wall") state.map.walls.splice(state.selected.index, 1);
    else state.map.spawns.splice(state.selected.index, 1);
    state.selected = null; apply();
  };
  document.getElementById("undo").onclick = () => {
    if (!state.history.length) return;
    state.future.push(snapshot()); restore(state.history.pop()); state.selected = null; apply();
  };
  document.getElementById("redo").onclick = () => {
    if (!state.future.length) return;
    state.history.push(snapshot()); restore(state.future.pop()); state.selected = null; apply();
  };
  document.getElementById("import-map").onchange = async (event) => {
    try {
      const raw = JSON.parse(await event.target.files[0].text());
      state.map = M.normalizeMap(raw);
      const box = M.bounds(state.map);
      state.point = { x: box ? (box[0] + box[2]) / 2 : 0, z: box ? (box[1] + box[3]) / 2 : 0 };
      state.history = []; state.future = []; state.selected = null;
      bind("map-name", "name", String); bind("floor-y", "floor_y", Number);
      fit(); apply();
    } catch (error) {
      status.textContent = error.message; status.style.color = "#ff7350";
    }
  };
  document.getElementById("export-map").onclick = () =>
    download(`${M.slug(state.map.name)}.json`, state.map);
  document.getElementById("export-match").onclick = () =>
    download(`${M.slug(state.map.name)}-match.json`, M.matchJson(state.map, state.point, { roundTime: 120, radius: 3 }));
  canvas.addEventListener("mousedown", pointerDown);
  canvas.addEventListener("mousemove", pointerMove);
  canvas.addEventListener("mouseup", pointerUp);
  canvas.addEventListener("mouseleave", () => {
    if (state.drag?.wallStart || state.drag?.boundaryStart) state.drag.preview = null;
    draw();
  });
  canvas.addEventListener("wheel", (event) => {
    event.preventDefault();
    state.view.scale = Math.max(2, Math.min(200, state.view.scale * (event.deltaY < 0 ? 1.1 : 0.9)));
    draw();
  }, { passive: false });
  canvas.addEventListener("contextmenu", (event) => event.preventDefault());
  window.addEventListener("resize", resize);
  window.addEventListener("keydown", (event) => {
    const modifier = event.ctrlKey || event.metaKey;
    const key = event.key.toLowerCase();
    const editing = ["INPUT", "TEXTAREA", "SELECT"].includes(document.activeElement?.tagName);
    if (modifier && (event.code === "KeyZ" || key === "z" || key === "я")) {
      event.preventDefault();
      (event.shiftKey ? document.getElementById("redo") : document.getElementById("undo")).click();
      return;
    }
    if (modifier && (event.code === "KeyY" || key === "y" || key === "н")) {
      event.preventDefault();
      document.getElementById("redo").click();
      return;
    }
    if (!modifier && !editing && (event.key === "Delete" || event.key === "Backspace")) {
      event.preventDefault();
      document.getElementById("delete").click();
    }
  });
  resize(); fit(); apply();
})();

