# dpc-gizmos

Dendritic Plateau Computation (DPC) and TickTockTokens as [gizmos](../gizmos): an exact
continuous-time event simulator of neurons whose dendritic segments hold plateau potentials,
with interactive figures for the blog post
[Computing with dendritic plateaus](https://leugering.science/thoughts/computing-with-dendritic-plateaus/).

Moved out of the gizmos repository (gizmos keeps the generic engines and tools; domain engines
live in their own repos, see gizmos' `docs/plugins.md`).

## Layout

| Path | What |
| :--- | :--- |
| `/` (Cargo.toml, `src/`, `instances/`) | A gizmo project: the `dpc-svg` engine's WASM module and the blog's four figures (`dpc-sequence1/2`, `dpc-coincidence1/2`). |
| `crates/gizmo-dpc` | The simulator: `DpcSvgGizmo` (pure SVG: neuron drawing + timeline), `DpcGizmo` (WebGPU explorer, feature `gpu`), and the `dpc` engine plugin (feature `plugin`: config validation for `gizmo validate` and Studio). |
| `crates/gizmo-dpc-studio` | Studio tab for `dpc-svg`: network editor and presets (`ui/dpc.js`, demo files from `assets/`). |

gizmos' `gizmo` CLI and its hosted Studio include `gizmo-dpc` (engine plugin, and the `dpc-svg` engine in Studio's WASM) and `gizmo-dpc-studio` by git, so there is no separate dpc Studio.
| `explorer/` | Second gizmo project: the WebGPU explorer (engine `dpc`, all five scenarios). |
| `assets/` | Network presets, neuron drawings and keyframes. |
| `scripts/` | `publish-blog.sh` (bundle into the blog). |

The crates depend on gizmos by git (`https://github.com/jleugeri/gizmos`).

## Use

```bash
gizmo studio .              # edit the figures in Studio (Network tab)
gizmo dev .                 # preview the instance pages
gizmo dev explorer          # the WebGPU explorer
gizmo validate .            # configs checked by the engine itself
scripts/publish-blog.sh     # bundle into ../jleugeri.github.io
```

## Next

A neuron instance editor: draw the dendritic tree once and generate both the network
(`engine/config.json`) and the matching drawing (`views/schema/`), replacing the hand-paired
presets in the Network tab.
