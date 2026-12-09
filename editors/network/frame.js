// Studio editor for `dpc/network@1` blocks, over editor protocol v1 (gizmos' docs/packages.md).
// `network.js` works on a small context: `inst.configText` (the block's JSON) and `commit()`.

import { connect } from './protocol.js';
import { networkEditor } from './network.js';

const $ = (id) => document.getElementById(id);
const inst = { configText: '{}' };

const ctx = {
  inst,
  setStatus(msg, isError = false) {
    $('status').textContent = msg || '';
    $('status').className = isError ? 'err' : '';
  },
  commit() {
    try {
      studio.change(JSON.parse(inst.configText));
      ctx.setStatus('');
    } catch (err) {
      ctx.setStatus(`Config JSON error: ${err.message}`, true);
    }
    render();
  },
};

function render() {
  const box = $('editor');
  const y = scrollY;
  box.replaceChildren();
  networkEditor.render(box, ctx);
  scrollTo(0, y);
}

function showIssues(list) {
  $('issues').replaceChildren(
    ...list.map((i) => {
      const li = document.createElement('li');
      li.className = i.severity === 'error' ? 'issue' : '';
      li.textContent = (i.at ? `${i.at}: ` : '') + i.message;
      return li;
    })
  );
}

const studio = connect({
  types: ['dpc/network@1'],
  load(m) {
    inst.configText = JSON.stringify(m.value ?? {}, null, 2);
    showIssues(m.issues || []);
    render();
  },
  issues: showIssues,
});
