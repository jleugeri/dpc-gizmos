// DPC Neuron morphology editor (`dpc/morphology@1`).
// Views:
//   morphology  Main pane: interactive SVG where compartments can be dragged and synapses added.
//   inspector   Sidebar: properties of the selected compartment or input synapse.

export const types = ['dpc/morphology@1'];

export const views = [
  { id: 'morphology', label: 'Neuron', place: 'main' },
  { id: 'inspector', label: 'Selected', place: 'sidebar' },
];

let styled = false;
function style() {
  if (styled) return;
  styled = true;
  document.head.append(
    Object.assign(document.createElement('link'), {
      rel: 'stylesheet',
      href: new URL('./morphology.css', import.meta.url).href,
    })
  );
}

const h = (tag, attrs = {}, ...kids) => {
  const n = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v == null || v === false) continue;
    if (k === 'class') n.className = v;
    else if (k === 'value') n.value = v;
    else if (k === 'checked') n.checked = !!v;
    else if (k.startsWith('on')) n.addEventListener(k.slice(2), v);
    else n.setAttribute(k, v === true ? '' : v);
  }
  for (const k of kids.flat(Infinity)) if (k != null && k !== false) n.append(k);
  return n;
};

const COMP_PALETTE = [
  [0.149, 0.635, 0.412],
  [0.149, 0.388, 0.922],
  [0.576, 0.2, 0.918],
  [0.918, 0.549, 0.047],
];

const INP_PALETTE = [
  [0.133, 0.773, 0.369],
  [0.753, 0.518, 0.988],
  [0.055, 0.647, 0.914],
  [0.918, 0.549, 0.047],
];

function toHex(c) {
  if (!Array.isArray(c)) return '#26a269';
  const b = (v) => Math.max(0, Math.min(255, Math.round((v ?? 0) * 255))).toString(16).padStart(2, '0');
  return `#${b(c[0])}${b(c[1])}${b(c[2])}`;
}

function fromHex(hex) {
  const m = /^#?([0-9a-f]{6})$/i.exec(hex || '');
  if (!m) return [0.149, 0.635, 0.412];
  const n = parseInt(m[1], 16);
  return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}

function uniqueId(used, base) {
  if (!used.has(base)) return base;
  for (let i = 2; ; i++) {
    const c = `${base}_${i}`;
    if (!used.has(c)) return c;
  }
}

export function open({ value, onChange, draw: packageDraw, show = () => {} }) {
  style();
  let cfg = structuredClone(value ?? { name: 'Neuron', compartments: [], inputs: [] });
  let last = JSON.stringify(cfg);
  let selected = null; // { kind: 'comp'|'input', id }
  let mode = 'select'; // 'select' | 'add-syn'
  let issuesList = [];
  const mounted = new Map();

  const allIds = () => new Set([
    ...(cfg.compartments || []).map((c) => c.id),
    ...(cfg.inputs || []).map((i) => i.id),
  ]);

  const updateSide = () => {
    const ok = selected && (
      (selected.kind === 'comp' && (cfg.compartments || []).some((c) => c.id === selected.id)) ||
      (selected.kind === 'input' && (cfg.inputs || []).some((i) => i.id === selected.id))
    );
    show('inspector', Boolean(ok));
  };

  const commit = (next) => {
    cfg = next;
    last = JSON.stringify(cfg);
    onChange(structuredClone(cfg));
    renderAll();
  };

  const addBranchUnder = (parentId) => {
    const next = structuredClone(cfg);
    next.compartments = next.compartments || [];
    const used = new Set([
      ...next.compartments.map((c) => c.id),
      ...(next.inputs || []).map((i) => i.id),
    ]);
    const id = uniqueId(used, `seg_${next.compartments.length + 1}`);
    const parent = parentId && next.compartments.some((c) => c.id === parentId)
      ? parentId
      : (next.compartments.find((c) => c.is_soma)?.id || next.compartments[0]?.id || null);
    next.compartments.push({
      id,
      label: `Seg ${next.compartments.length}`,
      color: [...COMP_PALETTE[next.compartments.length % COMP_PALETTE.length]],
      ...(parent ? { parent } : {}),
      is_soma: false,
    });
    selected = { kind: 'comp', id };
    commit(next);
  };

  const renderMain = (host) => {
    const bar = h('div', { class: 'dpc-m-bar' },
      h('button', {
        type: 'button',
        class: mode === 'select' ? 'on' : '',
        onclick: () => {
          mode = 'select';
          renderAll();
        },
      }, 'Select / Move'),
      h('button', {
        type: 'button',
        class: mode === 'add-syn' ? 'on' : '',
        title: 'Click a compartment to attach an input synapse',
        onclick: () => {
          mode = mode === 'add-syn' ? 'select' : 'add-syn';
          renderAll();
        },
      }, '+ Synapse'),
      h('button', {
        type: 'button',
        onclick: () => addBranchUnder(selected?.kind === 'comp' ? selected.id : null),
      }, '+ Branch'),
      h('button', {
        type: 'button',
        title: 'Reset manual compartment positions to automatic tree layout',
        onclick: () => {
          const next = structuredClone(cfg);
          for (const c of next.compartments || []) delete c.pos;
          commit(next);
        },
      }, 'Auto layout'),
      h('span', { class: 'dpc-m-hint' },
        mode === 'add-syn'
          ? 'Click any compartment to place a synapse there.'
          : 'Drag compartments to move; click to inspect.')
    );

    const canvas = h('div', { class: `dpc-m-canvas${mode === 'add-syn' ? ' add-syn' : ''}` });
    try {
      canvas.innerHTML = packageDraw('morphology', cfg);
    } catch (e) {
      canvas.replaceChildren(h('div', { class: 'dpc-m-danger' }, `Cannot draw neuron: ${e.message || e}`));
    }

    const svg = canvas.querySelector('svg');
    if (svg) {
      if (selected) {
        const attr = selected.kind === 'comp' ? 'data-comp' : 'data-input';
        for (const el of svg.querySelectorAll(`[${attr}]`)) {
          if (el.getAttribute(attr) === selected.id) el.classList.add('dpc-sel');
        }
      }

      const svgCoords = (clientX, clientY) => {
        const pt = svg.createSVGPoint();
        pt.x = clientX;
        pt.y = clientY;
        const ctm = svg.getScreenCTM();
        if (!ctm) return [0, 0];
        const p = pt.matrixTransform(ctm.inverse());
        return [p.x, p.y];
      };

      svg.addEventListener('pointerdown', (ev) => {
        if (ev.button !== 0) return;
        const compEl = ev.target.closest?.('[data-comp]');
        const inpEl = ev.target.closest?.('[data-input]');

        if (mode === 'add-syn' && compEl) {
          ev.preventDefault();
          const compId = compEl.getAttribute('data-comp');
          const bodyEl = svg.querySelector(`[data-comp="${CSS.escape(compId)}"][id$="-body"]`) || compEl;
          const bbox = bodyEl.getBBox();
          const [, sy] = svgCoords(ev.clientX, ev.clientY);
          const yFrac = Math.max(0.05, Math.min(0.95, (sy - bbox.y) / Math.max(1, bbox.height)));
          const next = structuredClone(cfg);
          next.inputs = next.inputs || [];
          const used = allIds();
          const id = uniqueId(used, `syn_${next.inputs.length + 1}`);
          next.inputs.push({
            id,
            label: `s${next.inputs.length + 1}`,
            color: [...INP_PALETTE[next.inputs.length % INP_PALETTE.length]],
            target: compId,
            y_frac: Number(yFrac.toFixed(2)),
          });
          mode = 'select';
          selected = { kind: 'input', id };
          commit(next);
          return;
        }

        if (inpEl) {
          selected = { kind: 'input', id: inpEl.getAttribute('data-input') };
          renderAll();
          return;
        }

        if (compEl) {
          ev.preventDefault();
          const compId = compEl.getAttribute('data-comp');
          selected = { kind: 'comp', id: compId };
          const bodyEl = svg.querySelector(`[data-comp="${CSS.escape(compId)}"][id$="-body"]`) || compEl;
          const bbox = bodyEl.getBBox();
          const baseCx = bbox.x + bbox.width / 2;
          const baseCy = bbox.y + bbox.height / 2;
          const [sx0, sy0] = svgCoords(ev.clientX, ev.clientY);
          let moved = false;
          document.body.classList.add('gizmo-dragging');

          const move = (e2) => {
            const [sx1, sy1] = svgCoords(e2.clientX, e2.clientY);
            const dx = sx1 - sx0;
            const dy = sy1 - sy0;
            if (Math.hypot(dx, dy) > 2) moved = true;
            for (const el of svg.querySelectorAll(`[data-comp="${CSS.escape(compId)}"]`)) {
              el.setAttribute('transform', `translate(${dx},${dy})`);
            }
          };
          const up = (e2) => {
            window.removeEventListener('pointermove', move);
            window.removeEventListener('pointerup', up);
            window.removeEventListener('pointercancel', up);
            document.body.classList.remove('gizmo-dragging');
            if (!moved) {
              renderAll();
              return;
            }
            const [sx1, sy1] = svgCoords(e2.clientX, e2.clientY);
            const nx = Math.round((baseCx + (sx1 - sx0)) * 10) / 10;
            const ny = Math.round((baseCy + (sy1 - sy0)) * 10) / 10;
            const next = structuredClone(cfg);
            const c = next.compartments.find((x) => x.id === compId);
            if (c) c.pos = [nx, ny];
            commit(next);
          };
          window.addEventListener('pointermove', move);
          window.addEventListener('pointerup', up);
          window.addEventListener('pointercancel', up);
          return;
        }

        if (selected) {
          selected = null;
          renderAll();
        }
      });
    }

    const issuesEl = h('ul', { class: 'dpc-m-issues' }, issuesList.map((i) =>
      h('li', { class: i.severity === 'error' ? 'err' : '' }, (i.at ? `${i.at}: ` : '') + i.message)
    ));
    host.replaceChildren(h('div', { class: 'dpc-m-wrap' }, bar, canvas, issuesEl));
  };

  const renderInspector = (host) => {
    if (!selected) return host.replaceChildren();
    if (selected.kind === 'comp') {
      const idx = (cfg.compartments || []).findIndex((c) => c.id === selected.id);
      if (idx < 0) return host.replaceChildren();
      const c = cfg.compartments[idx];
      const parentSel = h('select', {
        onchange: (e) => {
          const next = structuredClone(cfg);
          const v = e.target.value;
          if (v) next.compartments[idx].parent = v;
          else delete next.compartments[idx].parent;
          commit(next);
        },
      },
        h('option', { value: '' }, '— (root / soma)'),
        cfg.compartments.filter((o) => o.id !== c.id).map((o) => h('option', { value: o.id }, o.label || o.id))
      );
      parentSel.value = c.parent || '';

      host.replaceChildren(h('div', { class: 'dpc-m-side' },
        h('label', {}, 'Id', h('input', {
          type: 'text',
          value: c.id,
          onchange: (e) => {
            const nid = e.target.value.trim();
            if (!nid || (nid !== c.id && allIds().has(nid))) return;
            const next = structuredClone(cfg);
            const old = next.compartments[idx].id;
            next.compartments[idx].id = nid;
            for (const o of next.compartments) if (o.parent === old) o.parent = nid;
            for (const inp of next.inputs || []) if (inp.target === old) inp.target = nid;
            selected = { kind: 'comp', id: nid };
            commit(next);
          },
        })),
        h('label', {}, 'Label', h('input', {
          type: 'text',
          value: c.label || '',
          onchange: (e) => {
            const next = structuredClone(cfg);
            next.compartments[idx].label = e.target.value;
            commit(next);
          },
        })),
        h('label', {}, 'Colour', h('input', {
          type: 'color',
          value: toHex(c.color),
          onchange: (e) => {
            const next = structuredClone(cfg);
            next.compartments[idx].color = fromHex(e.target.value);
            commit(next);
          },
        })),
        h('label', {}, 'Parent', parentSel),
        h('label', { class: 'dpc-m-check' },
          h('input', {
            type: 'checkbox',
            checked: Boolean(c.is_soma),
            onchange: (e) => {
              const next = structuredClone(cfg);
              next.compartments[idx].is_soma = e.target.checked;
              commit(next);
            },
          }),
          'Soma'
        ),
        h('div', { class: 'dpc-m-acts' },
          h('button', { type: 'button', onclick: () => addBranchUnder(c.id) }, '+ Child branch'),
          c.pos
            ? h('button', {
              type: 'button',
              onclick: () => {
                const next = structuredClone(cfg);
                delete next.compartments[idx].pos;
                commit(next);
              },
            }, 'Reset pos')
            : null,
          h('button', {
            type: 'button',
            class: 'dpc-m-danger',
            disabled: cfg.compartments.length <= 1,
            onclick: () => {
              const next = structuredClone(cfg);
              const removed = next.compartments.splice(idx, 1)[0];
              for (const o of next.compartments) if (o.parent === removed.id) delete o.parent;
              next.inputs = (next.inputs || []).filter((inp) => inp.target !== removed.id);
              selected = null;
              commit(next);
            },
          }, 'Delete')
        )
      ));
      return;
    }

    const idx = (cfg.inputs || []).findIndex((i) => i.id === selected.id);
    if (idx < 0) return host.replaceChildren();
    const inp = cfg.inputs[idx];
    const tgtSel = h('select', {
      onchange: (e) => {
        const next = structuredClone(cfg);
        next.inputs[idx].target = e.target.value;
        commit(next);
      },
    }, (cfg.compartments || []).map((c) => h('option', { value: c.id }, c.label || c.id)));
    tgtSel.value = inp.target;

    host.replaceChildren(h('div', { class: 'dpc-m-side' },
      h('label', {}, 'Id', h('input', {
        type: 'text',
        value: inp.id,
        onchange: (e) => {
          const nid = e.target.value.trim();
          if (!nid || (nid !== inp.id && allIds().has(nid))) return;
          const next = structuredClone(cfg);
          next.inputs[idx].id = nid;
          selected = { kind: 'input', id: nid };
          commit(next);
        },
      })),
      h('label', {}, 'Label', h('input', {
        type: 'text',
        value: inp.label || '',
        onchange: (e) => {
          const next = structuredClone(cfg);
          next.inputs[idx].label = e.target.value;
          commit(next);
        },
      })),
      h('label', {}, 'Colour', h('input', {
        type: 'color',
        value: toHex(inp.color),
        onchange: (e) => {
          const next = structuredClone(cfg);
          next.inputs[idx].color = fromHex(e.target.value);
          commit(next);
        },
      })),
      h('label', {}, 'Target compartment', tgtSel),
      h('label', {}, `Attachment (${Math.round((inp.y_frac ?? 0.5) * 100)}%)`, h('input', {
        type: 'range',
        min: '0.05',
        max: '0.95',
        step: '0.05',
        value: String(inp.y_frac ?? 0.5),
        onchange: (e) => {
          const next = structuredClone(cfg);
          next.inputs[idx].y_frac = parseFloat(e.target.value);
          commit(next);
        },
      })),
      h('button', {
        type: 'button',
        class: 'dpc-m-danger',
        onclick: () => {
          const next = structuredClone(cfg);
          next.inputs.splice(idx, 1);
          selected = null;
          commit(next);
        },
      }, 'Delete synapse')
    ));
  };

  const renderAll = () => {
    updateSide();
    for (const [id, host] of mounted) {
      if (id === 'morphology') renderMain(host);
      else if (id === 'inspector' && !host.contains(document.activeElement)) renderInspector(host);
    }
  };

  return {
    mount(id, host) {
      mounted.set(id, host);
      renderAll();
      return () => {
        mounted.delete(id);
        host.replaceChildren();
      };
    },
    update(next) {
      const s = JSON.stringify(next ?? null);
      if (s === last || !next) return;
      last = s;
      cfg = structuredClone(next);
      renderAll();
    },
    issues(list) {
      issuesList = list || [];
      const host = mounted.get('morphology');
      if (host) renderMain(host);
    },
    close() {
      mounted.clear();
    },
  };
}
