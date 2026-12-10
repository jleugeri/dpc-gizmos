// The network editor: an in-page editor (gizmos' docs/packages.md) for `dpc/network@1` blocks,
// with one main view, `network`: the neuron as the package draws it (gizmo-dpc's `drawing`, the
// drawing figures get too), then its inputs, compartments, synapses, and what readers may drag.

import { networkEditor } from './network.js';

export const types = ['dpc/network@1'];

export const views = [{ id: 'network', label: 'Network', place: 'main' }];

let styled = false;
function style() {
  if (styled) return;
  styled = true;
  document.head.append(Object.assign(document.createElement('link'), { rel: 'stylesheet', href: new URL('./network.css', import.meta.url).href }));
}

export function open({ value, onChange, draw: packageDraw }) {
  style();
  let cfg = structuredClone(value ?? {});
  let issues = [];
  const mounted = new Set();

  // The neuron drawn from the network, or why it cannot be.
  function neuron() {
    const fig = document.createElement('div');
    fig.className = 'dpc-net-neuron';
    try {
      fig.innerHTML = packageDraw('neuron', cfg);
    } catch (e) {
      fig.classList.add('dpc-net-error');
      fig.textContent = `The neuron cannot be drawn: ${e.message || e}`;
    }
    return fig;
  }

  function draw(el) {
    const y = el.scrollTop;
    const box = document.createElement('div');
    box.className = 'dpc-net';
    networkEditor.render(box, cfg, () => {
      onChange(structuredClone(cfg));
      for (const m of mounted) draw(m);
    });
    const list = document.createElement('ul');
    list.className = 'dpc-net-issues';
    for (const i of issues) {
      const li = document.createElement('li');
      li.className = i.severity === 'error' ? 'dpc-net-error' : '';
      li.textContent = (i.at ? `${i.at}: ` : '') + i.message;
      list.append(li);
    }
    el.replaceChildren(neuron(), box, list);
    el.scrollTop = y;
  }

  return {
    mount(view, el) {
      mounted.add(el);
      draw(el);
      return () => {
        mounted.delete(el);
        el.replaceChildren();
      };
    },
    update(next) {
      const text = JSON.stringify(next ?? {});
      if (text === JSON.stringify(cfg)) return;
      cfg = structuredClone(next ?? {});
      for (const el of mounted) if (!el.contains(document.activeElement)) draw(el);
    },
    issues(list) {
      issues = list;
      for (const el of mounted) draw(el);
    },
    close() {
      mounted.clear();
    },
  };
}
