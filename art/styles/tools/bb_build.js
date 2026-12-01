// Blockbench build for styles: run with the execute_script tool, params
// {specs: ["<abs path>/art/styles/<style>/spec.json", ...], keep_last: true,
//  only: ["tachometer_wall", "part/tachometer_housing_wall"]} (only: optional, the
// models to build; all of them without it). Paths inside a spec are relative
// to the spec's folder.
// For each model in the spec: a new java_block project, its textures loaded
// from file (id = the model's texture key), the cubes with relative auto UVs
// (autouv 2), saved as .bbmodel, compiled with Codecs.java_block.compile()
// and written as the block model with the resource ids put back.
return (async () => {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const dirs = ['north', 'south', 'east', 'west', 'up', 'down'];
  const report = [];
  for (let n = 0; n < params.specs.length; n++) {
  const spec = JSON.parse(await (await fetch('file://' + params.specs[n])).text());
  const base = params.specs[n].replace(/[^/]*$/, '');
  const abs = (p) => (p.startsWith('/') ? p : base + p);
  const todo = spec.specs.filter((s) => !params.only || params.only.includes(s.out));
  for (let i = 0; i < todo.length; i++) {
    const s = todo[i];
    while (Project) { await Project.close(true); await sleep(50); }
    newProject(Formats.java_block);
    Project.name = s.out.replace('/', '_');
    const tex = {};
    for (const [k, t] of Object.entries(s.textures)) {
      tex[k] = new Texture({ name: k }).fromPath(abs(t.file)).add(false);
    }
    await sleep(400);
    for (const [k, t] of Object.entries(tex)) { t.id = k; t.name = k; }
    for (const e of s.elements) {
      const o = { name: e.name, from: e.from, to: e.to, autouv: 2 };
      if (e.rotation) {
        const r = [0, 0, 0];
        r['xyz'.indexOf(e.rotation.axis)] = e.rotation.angle;
        o.rotation = r;
        o.origin = e.rotation.origin;
      }
      const c = new Cube(o).init();
      for (const d of dirs) c.faces[d].texture = e.faces[d] ? tex[e.faces[d]].uuid : null;
      c.mapAutoUV();
    }
    Canvas.updateAll();
    let j = Codecs.java_block.compile();
    if (typeof j === 'string') j = JSON.parse(j);
    const out = {};
    if (s.parent) out.parent = s.parent;
    out.textures = {};
    for (const [k, t] of Object.entries(s.textures)) out.textures[k] = t.res;
    out.textures.particle = s.textures[s.particle].res;
    out.elements = j.elements.map((e) => { delete e.name; return e; });
    Blockbench.writeFile(abs(s.model), { content: JSON.stringify(out, null, 1) + '\n' });
    let bb = Codecs.project.compile();
    if (typeof bb !== 'string') bb = JSON.stringify(bb);
    Blockbench.writeFile(abs(s.bbmodel), { content: bb });
    report.push(`${spec.style} ${s.out}: ${out.elements.length} cubes`);
    if (params.keep_last && n === params.specs.length - 1 && i === todo.length - 1) break;
  }
  }
  return report;
})();
