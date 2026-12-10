# dpc-gizmos

Dendritic Plateau Computation (DPC) and TickTockTokens as [gizmos](../gizmos): an exact
continuous-time event simulator of neurons whose dendritic segments hold plateau potentials,
with interactive figures for the blog post
[Computing with dendritic plateaus](https://leugering.science/thoughts/computing-with-dendritic-plateaus/).

Each figure is an instance of gizmos' trace player playing a network's simulation
(gizmos' `docs/packages.md`): the neuron is drawn, the network simulated as a trace, and
simulated again in the page when a reader drags input spikes, reverses their order or moves a
slider (plateau, PSP duration).

## Layout

| Path | What |
| :--- | :--- |
| `/` (Cargo.toml, `src/`, `instances/`) | A gizmo project: the trace player with a network to generate from (its module, and its own `gizmo` in `src/bin/gizmo.rs`) and the blog's four figures (`dpc-sequence1/2`, `dpc-coincidence1/2`), which are also the examples Studio and `gizmo new` offer. |
| `crates/gizmo-dpc` | The simulator, the neuron drawing (`drawing`), the simulation as a trace (`trace`), `DpcGizmo` (WebGPU explorer, feature `gpu`), and (feature `package`) `DpcNetwork`, a `dpc/network@1` block any gizmo can generate its drawing from (`dpc/neuron@1`) and a trace player its trace (`dpc/simulate@1`, live), and the package `dpc` (the explorer). |
| `editors/network/` | The network editor for `dpc/network@1` blocks, a module Studio runs in its page (`editor.js`). `gizmo-dpc` declares the folder in its Cargo.toml and offers the editor with its feature `editor`, so a Studio built with it (e.g. [gizmo-studio](https://github.com/jleugeri/gizmo-studio)) copies and serves it; it is not hosted on its own. |
| `explorer/` | Second gizmo project: the WebGPU explorer (package `dpc`). |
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
gizmo-player = { path = "../gizmos/crates/gizmo-player" }
gizmo-components = { path = "../gizmos/crates/gizmo-components" }
gizmo-cli = { path = "../gizmos/crates/gizmo-cli" }
```

## Use

`gizmo` (gizmos' CLI) hands these to the project's own `gizmo`:

```bash
gizmo dev .                 # preview the instances, rebuilt on every change
gizmo validate .            # every instance, checked by the package
gizmo new my-figure --example=dpc-sequence1   # a new figure from one of the four
gizmo dev explorer          # the WebGPU explorer
scripts/publish-blog.sh     # bundle into ../jleugeri.github.io
```

Edit instances in Gizmo Studio: open this project's module (`gizmo bundle . --tar …`, or a
running `gizmo dev`) or use the hosted Studio, whose trace player has the network built in
(“+ New instance”, Trace player, from one of the four figures).

## Next

A neuron editor that edits the tree on the drawing itself (today the network editor's tables,
with the drawing above them).
