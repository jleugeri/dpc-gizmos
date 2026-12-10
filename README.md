# dpc-gizmos

Dendritic Plateau Computation (DPC) and TickTockTokens as [gizmos](../gizmos): an exact
continuous-time event simulator of neurons whose dendritic segments hold plateau potentials,
with interactive figures for the blog post
[Computing with dendritic plateaus](https://leugering.science/thoughts/computing-with-dendritic-plateaus/).

Gizmo packages (gizmos' `docs/packages.md`): each figure is an instance of a package compiled
from this repository.

## Layout

| Path | What |
| :--- | :--- |
| `/` (Cargo.toml, `src/`, `instances/`) | A gizmo project: the package `dpc-svg` (its module, and its own `gizmo` in `src/bin/gizmo.rs`) and the blog's four figures (`dpc-sequence1/2`, `dpc-coincidence1/2`). |
| `crates/gizmo-dpc` | The simulator: `DpcSvgGizmo` (pure SVG: neuron drawing + timeline), `DpcGizmo` (WebGPU explorer, feature `gpu`), and the packages (feature `package`): `dpc-svg`, whose `/network` block is a `dpc/network@1`, and `dpc` (the explorer). |
| `editors/network/` | The network editor for `dpc/network@1` blocks, a module Studio runs in its page (`editor.js`). `gizmo-dpc` declares the folder in its Cargo.toml and offers the editor with its feature `editor`, so a Studio built with it (e.g. [gizmo-studio](https://github.com/jleugeri/gizmo-studio)) copies and serves it; it is not hosted on its own. |
| `explorer/` | Second gizmo project: the WebGPU explorer (package `dpc`). |
| `assets/` | Network presets (the demo instance uses `dpc-sequence1`). The neuron is drawn from its network (`gizmo_dpc::drawing`): the network editor shows it, and `dpc-svg`'s drawing comes from it (adaptor `dpc/neuron@1`). |
| `scripts/` | `publish-blog.sh` (bundle into the blog). |

The crates depend on gizmos by git (`https://github.com/jleugeri/gizmos`); gizmos' Studio
includes `gizmo-dpc` by git. To build against a local gizmos checkout, patch it in a local
`.cargo/config.toml` (gitignored):

```toml
[patch."https://github.com/jleugeri/gizmos"]
gizmo-core = { path = "../gizmos/crates/gizmo-core" }
gizmo-keyframes = { path = "../gizmos/crates/gizmo-keyframes" }
gizmo-timeline = { path = "../gizmos/crates/gizmo-timeline" }
gizmo-package = { path = "../gizmos/crates/gizmo-package" }
gizmo-components = { path = "../gizmos/crates/gizmo-components" }
gizmo-cli = { path = "../gizmos/crates/gizmo-cli" }
```

## Use

`gizmo` (gizmos' CLI) hands these to the project's own `gizmo`:

```bash
gizmo dev .                 # preview the instances, rebuilt on every change
gizmo validate .            # every instance, checked by the package
gizmo new my-figure         # a new instance from the package's demo
gizmo dev explorer          # the WebGPU explorer
scripts/publish-blog.sh     # bundle into ../jleugeri.github.io
```

Edit instances in Gizmo Studio: open this project's module (`gizmo bundle . --tar …`, or a
running `gizmo dev`) or use the hosted Studio, which has `dpc-svg` built in.

## Next

A neuron editor that edits the tree on the drawing itself (today the network editor's tables,
with the drawing above them).
