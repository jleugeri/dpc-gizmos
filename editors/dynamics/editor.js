// DPC Simulation dynamics editor (`dpc/dynamics@1`).
// Combines the live simulated `TraceSet` timeline (editable on input spike channels)
// with parameter tables for input trains, compartment thresholds/plateaus, and synapses.

export const types = ['dpc/dynamics@1'];

export const views = [{ id: 'dynamics', label: 'Simulation', place: 'main' }];

let styled = false;
function style() {
  if (styled) return;
  styled = true;
  document.head.append(
    Object.assign(document.createElement('link'), {
      rel: 'stylesheet',
      href: new URL('./dynamics.css', import.meta.url).href,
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

function readSimulatedTrace(context) {
  const bytes = context?.()?.generated?.get?.('instance.json');
  if (!bytes) return null;
  try {
    const doc = JSON.parse(new TextDecoder().decode(bytes));
    return doc?.trace && Array.isArray(doc.trace.channels) ? doc.trace : null;
  } catch {
    return null;
  }
}

export function open({ value, onChange, context, traceTimeline }) {
  style();
  let cfg = structuredClone(value ?? { sim_duration_ms: 500, inputs: [], compartments: [], synapses: [], lanes: [] });
  let lastCfg = JSON.stringify(cfg);
  let lastSim = '';
  let issuesList = [];
  const mounted = new Set();

  const commit = (next) => {
    cfg = next;
    lastCfg = JSON.stringify(cfg);
    onChange(structuredClone(cfg));
    renderAll(true);
  };

  const renderTimelineOnly = (host) => {
    const tlHost = host.querySelector('.dpc-d-timeline');
    if (!tlHost) return;
    const simTrace = readSimulatedTrace(context);
    lastSim = JSON.stringify(simTrace);
    if (!traceTimeline || !simTrace) {
      tlHost.replaceChildren(h('div', { class: 'ps-note' }, 'Simulated trace appears once the instance is valid.'));
      return;
    }
    const inputIds = new Set(simTrace.channels.filter((c) => c.kind === 'events').map((c) => c.id));
    traceTimeline(tlHost, simTrace, {
      editable: false,
      editableChannels: inputIds,
      onChange: (editedTrace) => {
        const next = structuredClone(cfg);
        next.inputs = next.inputs || [];
        for (const ch of editedTrace.channels) {
          if (ch.kind !== 'events') continue;
          let inp = next.inputs.find((x) => x.id === ch.id);
          if (!inp) {
            inp = { id: ch.id, first_ms: 50, isi_ms: 0, duration_ms: next.sim_duration_ms ?? 500 };
            next.inputs.push(inp);
          }
          inp.spikes = [...(ch.events || [])];
        }
        commit(next);
      },
    });
  };

  const renderFull = (host) => {
    const morph = context?.()?.doc?.morphology || null;
    const hasMorph = Boolean(morph && Array.isArray(morph.compartments));
    const simTrace = readSimulatedTrace(context);
    lastSim = JSON.stringify(simTrace);

    const tlHost = h('div', { class: 'dpc-d-timeline' });
    const wrap = h('div', { class: 'dpc-d-wrap' },
      hasMorph
        ? h('div', { class: 'dpc-d-note' }, 'Compartments and input synapses come from the Neuron tab. Edit spike times on the timeline or tune parameters below.')
        : h('div', { class: 'dpc-d-note' }, 'Standalone simulation (no Neuron block). Edit spike times on the timeline or tune parameters below.'),
      tlHost
    );

    const durIn = h('input', {
      type: 'number',
      min: '1',
      step: '10',
      value: String(cfg.sim_duration_ms ?? 500),
      onchange: (e) => {
        const next = structuredClone(cfg);
        next.sim_duration_ms = Math.max(1, parseFloat(e.target.value) || 500);
        commit(next);
      },
    });
    wrap.append(h('div', { class: 'dpc-d-top' }, h('label', {}, 'Duration (ms)', durIn)));

    // --- Inputs table ---
    const inpIds = hasMorph
      ? (morph.inputs || []).map((i) => i.id)
      : (cfg.inputs || []).map((i) => i.id);
    const ensureInput = (next, id) => {
      next.inputs = next.inputs || [];
      let row = next.inputs.find((x) => x.id === id);
      if (!row) {
        row = { id, first_ms: 50, isi_ms: 0, duration_ms: next.sim_duration_ms ?? 500 };
        next.inputs.push(row);
      }
      return row;
    };

    const inpCols = hasMorph
      ? '1.1fr 70px 70px 70px auto'
      : '1.1fr 70px 70px 70px auto auto';
    const inpTable = h('div', { class: 'dpc-d-table', style: `grid-template-columns:${inpCols}` },
      h('span', { class: 'dpc-d-th' }, 'Input'),
      h('span', { class: 'dpc-d-th' }, 'First'),
      h('span', { class: 'dpc-d-th' }, 'ISI'),
      h('span', { class: 'dpc-d-th' }, 'Until'),
      h('span', { class: 'dpc-d-th' }, 'Spikes'),
      hasMorph ? null : h('span')
    );
    inpIds.forEach((id, idx) => {
      const mInp = hasMorph ? morph.inputs.find((x) => x.id === id) : null;
      const dInp = (cfg.inputs || []).find((x) => x.id === id) || {};
      const numField = (val, fn) => h('input', {
        type: 'number',
        step: 'any',
        value: String(val),
        onchange: (e) => {
          const v = parseFloat(e.target.value);
          if (!Number.isFinite(v)) return;
          const next = structuredClone(cfg);
          fn(ensureInput(next, id), v);
          commit(next);
        },
      });
      inpTable.append(
        hasMorph
          ? h('span', { title: id }, mInp?.label || id)
          : h('input', {
            type: 'text',
            value: dInp.label || id,
            onchange: (e) => {
              const next = structuredClone(cfg);
              next.inputs[idx].label = e.target.value;
              commit(next);
            },
          }),
        numField(dInp.first_ms ?? 50, (r, v) => { r.first_ms = v; delete r.spikes; }),
        numField(dInp.isi_ms ?? 0, (r, v) => { r.isi_ms = v; delete r.spikes; }),
        numField(dInp.duration_ms ?? cfg.sim_duration_ms ?? 500, (r, v) => { r.duration_ms = v; delete r.spikes; }),
        Array.isArray(dInp.spikes)
          ? h('button', {
            type: 'button',
            title: 'Clear hand-edited spikes and use First/ISI/Until again',
            onclick: () => {
              const next = structuredClone(cfg);
              const r = next.inputs.find((x) => x.id === id);
              if (r) delete r.spikes;
              commit(next);
            },
          }, `Reset (${dInp.spikes.length})`)
          : h('span', { class: 'dpc-d-note' }, 'train'),
        hasMorph
          ? null
          : h('button', {
            type: 'button',
            onclick: () => {
              const next = structuredClone(cfg);
              next.inputs.splice(idx, 1);
              commit(next);
            },
          }, '×')
      );
    });
    wrap.append(h('details', { class: 'dpc-d-sec', open: true },
      h('summary', {}, `Inputs (${inpIds.length})`),
      inpTable,
      hasMorph
        ? null
        : h('button', {
          type: 'button',
          class: 'dpc-d-add',
          onclick: () => {
            const next = structuredClone(cfg);
            next.inputs = next.inputs || [];
            const id = `in_${next.inputs.length + 1}`;
            next.inputs.push({ id, label: id, first_ms: 50, isi_ms: 0, duration_ms: next.sim_duration_ms ?? 500 });
            commit(next);
          },
        }, '+ Input')
    ));

    // --- Compartments table ---
    const compIds = hasMorph
      ? (morph.compartments || []).map((c) => c.id)
      : (cfg.compartments || []).map((c) => c.id);
    const ensureComp = (next, id) => {
      next.compartments = next.compartments || [];
      let row = next.compartments.find((x) => x.id === id);
      if (!row) {
        const mC = hasMorph ? morph.compartments.find((x) => x.id === id) : null;
        row = {
          id,
          is_soma: Boolean(mC?.is_soma),
          syn_threshold: 2,
          branch_threshold: 0,
          inh_threshold: 0,
          plateau_duration: mC?.is_soma ? 5 : 100,
        };
        next.compartments.push(row);
      }
      return row;
    };
    const compCols = hasMorph ? '1.2fr 68px 68px 68px 76px' : '1.2fr 68px 68px 68px 76px auto';
    const compTable = h('div', { class: 'dpc-d-table', style: `grid-template-columns:${compCols}` },
      h('span', { class: 'dpc-d-th' }, 'Compartment'),
      h('span', { class: 'dpc-d-th' }, 'Syn θ'),
      h('span', { class: 'dpc-d-th' }, 'Br θ'),
      h('span', { class: 'dpc-d-th' }, 'Inh θ'),
      h('span', { class: 'dpc-d-th' }, 'Plateau'),
      hasMorph ? null : h('span')
    );
    compIds.forEach((id, idx) => {
      const mC = hasMorph ? morph.compartments.find((x) => x.id === id) : null;
      const dC = (cfg.compartments || []).find((x) => x.id === id) || {};
      const numField = (val, fn) => h('input', {
        type: 'number',
        step: 'any',
        value: String(val),
        onchange: (e) => {
          const v = parseFloat(e.target.value);
          if (!Number.isFinite(v)) return;
          const next = structuredClone(cfg);
          fn(ensureComp(next, id), v);
          commit(next);
        },
      });
      compTable.append(
        hasMorph
          ? h('span', { title: id }, mC?.label || id)
          : h('input', {
            type: 'text',
            value: dC.label || id,
            onchange: (e) => {
              const next = structuredClone(cfg);
              next.compartments[idx].label = e.target.value;
              commit(next);
            },
          }),
        numField(dC.syn_threshold ?? 2, (r, v) => (r.syn_threshold = v)),
        numField(dC.branch_threshold ?? 0, (r, v) => (r.branch_threshold = v)),
        numField(dC.inh_threshold ?? 0, (r, v) => (r.inh_threshold = v)),
        numField(dC.plateau_duration ?? (mC?.is_soma ? 5 : 100), (r, v) => (r.plateau_duration = v)),
        hasMorph
          ? null
          : h('button', {
            type: 'button',
            disabled: compIds.length <= 1,
            onclick: () => {
              const next = structuredClone(cfg);
              next.compartments.splice(idx, 1);
              commit(next);
            },
          }, '×')
      );
    });
    wrap.append(h('details', { class: 'dpc-d-sec', open: true },
      h('summary', {}, `Compartments (${compIds.length})`),
      compTable
    ));

    // --- Synapses table ---
    const syns = cfg.synapses || [];
    const srcOpts = [...inpIds, ...compIds];
    const synTable = h('div', { class: 'dpc-d-table', style: 'grid-template-columns:1fr 1fr 64px 64px 64px auto' },
      h('span', { class: 'dpc-d-th' }, 'From'),
      h('span', { class: 'dpc-d-th' }, 'To'),
      h('span', { class: 'dpc-d-th' }, 'w'),
      h('span', { class: 'dpc-d-th' }, 'PSP'),
      h('span', { class: 'dpc-d-th' }, 'Delay'),
      h('span')
    );
    syns.forEach((s, idx) => {
      const mkSel = (opts, cur, fn) => {
        const sel = h('select', {
          onchange: (e) => {
            const next = structuredClone(cfg);
            fn(next.synapses[idx], e.target.value);
            commit(next);
          },
        }, opts.map((o) => h('option', { value: o }, o)));
        sel.value = cur;
        return sel;
      };
      const numField = (val, fn) => h('input', {
        type: 'number',
        step: 'any',
        value: String(val),
        onchange: (e) => {
          const v = parseFloat(e.target.value);
          if (!Number.isFinite(v)) return;
          const next = structuredClone(cfg);
          fn(next.synapses[idx], v);
          commit(next);
        },
      });
      synTable.append(
        mkSel(srcOpts, s.from, (r, v) => (r.from = v)),
        mkSel(compIds, s.to, (r, v) => (r.to = v)),
        numField(s.weight ?? 1, (r, v) => (r.weight = v)),
        numField(s.psp_duration ?? 3, (r, v) => (r.psp_duration = v)),
        numField(s.delay_ms ?? 0, (r, v) => (r.delay_ms = v)),
        h('button', {
          type: 'button',
          onclick: () => {
            const next = structuredClone(cfg);
            next.synapses.splice(idx, 1);
            commit(next);
          },
        }, '×')
      );
    });
    wrap.append(h('details', { class: 'dpc-d-sec', open: false },
      h('summary', {}, `Synapses (${syns.length})`),
      synTable,
      h('button', {
        type: 'button',
        class: 'dpc-d-add',
        onclick: () => {
          const next = structuredClone(cfg);
          next.synapses = next.synapses || [];
          next.synapses.push({
            from: srcOpts[0] || '',
            to: compIds[0] || '',
            weight: 1,
            psp_duration: 3,
            delay_ms: 0,
          });
          commit(next);
        },
      }, '+ Synapse')
    ));

    const issuesEl = h('ul', { class: 'dpc-d-issues' }, issuesList.map((i) =>
      h('li', { class: i.severity === 'error' ? 'err' : '' }, (i.at ? `${i.at}: ` : '') + i.message)
    ));
    wrap.append(issuesEl);

    host.replaceChildren(wrap);
    renderTimelineOnly(host);
  };

  const renderAll = (forceFull = false) => {
    for (const host of mounted) {
      if (forceFull || !host.contains(document.activeElement)) {
        renderFull(host);
      } else {
        // Always refresh the live simulated timeline even while a parameter input below has focus.
        renderTimelineOnly(host);
      }
    }
  };

  return {
    mount(id, host) {
      mounted.add(host);
      renderFull(host);
      return () => {
        mounted.delete(host);
        host.replaceChildren();
      };
    },
    update(next) {
      const cfgStr = JSON.stringify(next ?? null);
      const simStr = JSON.stringify(readSimulatedTrace(context));
      if (cfgStr === lastCfg && simStr === lastSim) return;
      if (next && cfgStr !== lastCfg) {
        lastCfg = cfgStr;
        cfg = structuredClone(next);
      }
      renderAll(false);
    },
    issues(list) {
      issuesList = list || [];
      for (const host of mounted) renderFull(host);
    },
    close() {
      mounted.clear();
    },
  };
}
