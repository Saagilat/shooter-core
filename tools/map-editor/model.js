/* Map3d model, legacy import and validation. */
(function () {
  function clone(value) {
    return JSON.parse(JSON.stringify(value));
  }

  function emptyMap() {
    return { name: "my_map", floor_y: 0, walls: [], spawns: [] };
  }

  function num(value, fallback) {
    const parsed = Number(value);
    return Number.isFinite(parsed) ? parsed : fallback;
  }

  function slug(value) {
    return String(value || "my_map").trim().replace(/\s+/g, "_").replace(/[^\w\-]/g, "_") || "my_map";
  }

  function wall(min, max) {
    return { min: min.map(Number), max: max.map(Number) };
  }

  function wallKey(item) {
    return `${item.min.join(",")}|${item.max.join(",")}`;
  }

  function reflectWall(item, axis, center) {
    if (axis === "x") {
      return {
        min: [2 * center.x - item.max[0], item.min[1], item.min[2]],
        max: [2 * center.x - item.min[0], item.max[1], item.max[2]],
      };
    }
    return {
      min: [item.min[0], item.min[1], 2 * center.z - item.max[2]],
      max: [item.max[0], item.max[1], 2 * center.z - item.min[2]],
    };
  }

  function reflectYaw(yaw, mirrorX, mirrorZ) {
    let value = yaw;
    if (mirrorX && mirrorZ) value = 180 + yaw;
    else if (mirrorX) value = -yaw;
    else if (mirrorZ) value = 180 - yaw;
    return ((value % 360) + 360) % 360;
  }

  function spawnKey(spawn) {
    return `${spawn.team}|${spawn.pos[0].toFixed(3)}|${spawn.pos[2].toFixed(3)}`;
  }

  /** Return original spawns plus X/Z reflections with new free slots. */
  function mirrorSpawns(spawns, mirrorX, mirrorZ, center) {
    const out = spawns.map((spawn) => ({ ...spawn, pos: [...spawn.pos] }));
    const used = [new Set(), new Set()];
    for (const spawn of out) used[spawn.team].add(spawn.slot);
    const seen = new Set(out.map(spawnKey));
    const next = [0, 0];
    for (const team of [0, 1]) {
      while (used[team].has(next[team])) next[team]++;
    }
    const add = (spawn) => {
      const reflected = { ...spawn, team: spawn.team === 0 ? 1 : 0, pos: [...spawn.pos] };
      const key = spawnKey(reflected);
      if (seen.has(key)) return;
      seen.add(key);
      while (used[reflected.team].has(next[reflected.team])) next[reflected.team]++;
      out.push({ ...reflected, slot: next[reflected.team]++ });
    };
    for (const spawn of spawns) {
      if (mirrorX) {
        add({ ...spawn, pos: [2 * center.x - spawn.pos[0], spawn.pos[1], spawn.pos[2]], yaw: reflectYaw(spawn.yaw, true, false) });
      }
      if (mirrorZ) {
        add({ ...spawn, pos: [spawn.pos[0], spawn.pos[1], 2 * center.z - spawn.pos[2]], yaw: reflectYaw(spawn.yaw, false, true) });
      }
      if (mirrorX && mirrorZ) {
        add({
          ...spawn,
          pos: [2 * center.x - spawn.pos[0], spawn.pos[1], 2 * center.z - spawn.pos[2]],
          yaw: reflectYaw(spawn.yaw, true, true),
        });
      }
    }
    return out;
  }

  /** Return original walls plus X/Z reflections, de-duplicated. */
  function mirrorWalls(walls, mirrorX, mirrorZ, center) {
    const out = [];
    const seen = new Set();
    const add = (item) => {
      const key = wallKey(item);
      if (!seen.has(key)) { seen.add(key); out.push(item); }
    };
    for (const item of walls) {
      add(item);
      if (mirrorX) add(reflectWall(item, "x", center));
      if (mirrorZ) add(reflectWall(item, "z", center));
      if (mirrorX && mirrorZ) add(reflectWall(reflectWall(item, "x", center), "z", center));
    }
    return out;
  }

  function legacyWall(segment) {
    const [x1, z1, x2, z2] = segment.map(Number);
    const t = 0.125;
    return wall(
      [Math.min(x1, x2) - (x1 === x2 ? t : 0), 0, Math.min(z1, z2) - (z1 === z2 ? t : 0)],
      [Math.max(x1, x2) + (x1 === x2 ? t : 0), 4, Math.max(z1, z2) + (z1 === z2 ? t : 0)]
    );
  }

  function normalizeSpawns(spawns, legacy) {
    const next = [0, 0];
    return (spawns || []).map((spawn) => {
      const team = spawn.team === 1 ? 1 : 0;
      const slot = spawn.slot ?? next[team]++;
      next[team] = Math.max(next[team], slot + 1);
      return {
        team,
        slot,
        pos: legacy
          ? [num(spawn.pos?.[0], 0), 0, num(spawn.pos?.[1], 0)]
          : [num(spawn.pos?.[0], 0), num(spawn.pos?.[1], 0), num(spawn.pos?.[2], 0)],
        yaw: num(spawn.yaw ?? spawn.facing, 0),
        pitch: legacy ? 0 : num(spawn.pitch, 0),
      };
    });
  }

  function normalizeMap(raw) {
    if (!raw || typeof raw !== "object") throw new Error("map must be a JSON object");
    if (Array.isArray(raw.walls)) {
      const isLegacy = raw.walls.length > 0 && Array.isArray(raw.walls[0]);
      if (isLegacy || raw.width !== undefined) {
        return {
          name: raw.name || "my_map",
          floor_y: 0,
          walls: raw.walls.map(legacyWall),
          spawns: normalizeSpawns(raw.spawns, true),
        };
      }
      return {
        name: raw.name || "my_map",
        floor_y: num(raw.floor_y, 0),
        walls: raw.walls.map((item) => wall(item.min || [0, 0, 0], item.max || [1, 1, 1])),
        spawns: normalizeSpawns(raw.spawns, false),
      };
    }
    throw new Error("map has no walls array");
  }

  function bounds(map) {
    if (!map.walls.length) return null;
    let minX = Infinity, minZ = Infinity, maxX = -Infinity, maxZ = -Infinity;
    for (const item of map.walls) {
      minX = Math.min(minX, item.min[0]);
      minZ = Math.min(minZ, item.min[2]);
      maxX = Math.max(maxX, item.max[0]);
      maxZ = Math.max(maxZ, item.max[2]);
    }
    return [minX, minZ, maxX, maxZ];
  }

  function insideWall(map, x, z) {
    return map.walls.some((item) =>
      x > item.min[0] && x < item.max[0] && z > item.min[2] && z < item.max[2]
    );
  }

  function validate(map) {
    const errors = [];
    if (!map.name || !String(map.name).trim()) errors.push("map.name is empty");
    if (!Number.isFinite(map.floor_y)) errors.push("floor_y is not finite");
    if (!map.walls.length) errors.push("map has no walls (bounds are undefined)");
    map.walls.forEach((item, index) => {
      if (item.min.some((v) => !Number.isFinite(v)) || item.max.some((v) => !Number.isFinite(v))) {
        errors.push(`wall ${index}: non-finite min/max`);
      } else if (item.min[0] >= item.max[0] || item.min[1] >= item.max[1] || item.min[2] >= item.max[2]) {
        errors.push(`wall ${index}: min must be lower than max`);
      }
    });
    const box = bounds(map);
    const slots = { 0: new Set(), 1: new Set() };
    map.spawns.forEach((spawn, index) => {
      if (spawn.team !== 0 && spawn.team !== 1) errors.push(`spawn ${index}: team must be 0 or 1`);
      if (!Number.isInteger(spawn.slot) || spawn.slot < 0) errors.push(`spawn ${index}: slot must be non-negative integer`);
      else if (slots[spawn.team].has(spawn.slot)) errors.push(`spawn ${index}: duplicate slot ${spawn.slot} for team ${spawn.team}`);
      else slots[spawn.team].add(spawn.slot);
      if (spawn.pos.some((v) => !Number.isFinite(v))) errors.push(`spawn ${index}: non-finite position`);
      if (box && (spawn.pos[0] < box[0] || spawn.pos[0] > box[2] || spawn.pos[2] < box[1] || spawn.pos[2] > box[3])) {
        errors.push(`spawn ${index}: outside map bounds`);
      }
      if (insideWall(map, spawn.pos[0], spawn.pos[2])) errors.push(`spawn ${index}: inside a wall`);
    });
    for (const team of [0, 1]) {
      const values = [...slots[team]].sort((a, b) => a - b);
      values.forEach((value, index) => {
        if (value !== index) errors.push(`team ${team}: slots must be contiguous 0..${values.length - 1}`);
      });
    }
    return errors;
  }

  function matchJson(map, point, options) {
    const mapName = slug(map.name);
    return {
      name: `${map.name} match`,
      map: `content/maps/${mapName}.json`,
      world: "server/core/configs/world.json",
      weapon: "ar",
      max_distance_m: 100,
      round_time_s: num(options.roundTime, 120),
      seed: 1,
      point: [num(point.x, 0), num(map.floor_y, 0), num(point.z, 0)],
      point_radius_m: num(options.radius, 3),
      hold_time_s: 8,
      victory: "objective_timer",
    };
  }

  window.MapModel = {
    clone, emptyMap, normalizeMap, bounds, validate, matchJson, slug, insideWall, num, mirrorWalls, mirrorSpawns,
  };
})();
