//! The dpc gizmo packages (gizmos' `docs/packages.md`).
//!
//! | Package | Blocks | Views |
//! |---|---|---|
//! | `dpc-svg` | `/network` (`dpc/network@1`), `/views/schema` (keyed SVG), `/views/nav` | the neuron's drawing, the spike timeline, controls |
//! | `dpc` (feature `gpu`) | `/views/nav` | the WebGPU explorer |
//!
//! A network (`dpc/network@1`) is the simulator's network (inputs, compartments, synapses) plus
//! `lane_keys`, the drawing's key for each timeline lane, and `features`, what readers may drag.
//! Its editor is the network editor ([`NETWORK_EDITOR`]); with feature `editor` it comes with the
//! package, so a Studio built with it serves the editor itself. The neuron is drawn from the
//! network ([`crate::drawing`]): the drawing `neuron` (the editor shows it) and the adaptor
//! `dpc/neuron@1` (`/network` → `/views/schema`).

use gizmo_components::{KEYED_SVG, KeyedSvg, NavBar, SvgView, timeline};
use gizmo_core::Gizmo;
use gizmo_package::{Block, Component, Editor, Issue, Package, adaptor};
use serde_json::json;

use crate::DpcSvgGizmo;

/// The type of a network block.
pub const NETWORK: &str = "dpc/network@1";

/// The network editor (this repository's `editors/network/`, offered with feature `editor`; a
/// Studio's build copies the folder, `package.metadata.gizmo` in Cargo.toml).
pub const NETWORK_EDITOR: Editor = Editor {
    id: "dpc-network",
    label: "Network (dpc)",
    types: &[NETWORK],
    module: "editor.js",
};

/// The network editor as a component (no blocks; it only brings the editor).
struct NetworkEditor;

impl Component for NetworkEditor {
    fn editors(&self) -> Vec<Editor> {
        if cfg!(feature = "editor") {
            vec![NETWORK_EDITOR]
        } else {
            Vec::new()
        }
    }
}

/// `dpc-svg`: a dendritic-plateau network, simulated and drawn: the neuron (keyed SVG) next to a
/// timeline of its spikes and plateaus.
pub fn svg_package() -> Package {
    Package::new(
        "dpc-svg",
        "Dendritic plateau network",
        env!("CARGO_PKG_VERSION"),
    )
    .description("A neuron with dendritic plateaus: edit its network and see it drawn next to a timeline of its spikes and plateaus.")
    .block(Block::opaque("/network", NETWORK, "Network").main())
    .component(NetworkEditor)
    .component(SvgView::new("schema").label("Neuron"))
    .adapt(
        "/views/schema",
        "/network",
        adaptor("dpc/neuron@1", NETWORK, KEYED_SVG, |net, _| {
            crate::drawing::neuron(net)
                .map(crate::drawing::Neuron::keyed_svg)
                .map_err(|e| vec![Issue::error("", e)])
        }),
    )
    .drawing("neuron", |net| crate::drawing::neuron(net).map(|d| d.svg))
    .view(timeline("activity").labelled("Spikes and plateaus"))
    .component(NavBar::new("nav"))
    .check(|inst, issues| {
        if let Some(net) = inst.get("/network")
            && let Err(e) = DpcSvgGizmo::new().load_config(&net.to_string())
        {
            issues.push(Issue::error("/network", e));
        }
    })
    .with_demo(&demo().to_string())
    .engine(|inst| {
        let net = inst
            .get("/network")
            .ok_or_else(|| vec![Issue::error("/network", "missing")])?;
        let drawing: KeyedSvg = inst.typed("/views/schema")?;
        let mut g = DpcSvgGizmo::new();
        g.load_config(&net.to_string())
            .map_err(|e| vec![Issue::error("/network", e)])?;
        g.configure_view("schema", &drawing.keyframes.to_string())
            .map_err(|e| vec![Issue::error("/views/schema/keyframes", e)])?;
        Ok(Box::new(g) as Box<dyn Gizmo>)
    })
}

/// Sequence A → B on a one-segment neuron.
fn demo() -> serde_json::Value {
    let parse = |s: &str| serde_json::from_str::<serde_json::Value>(s).expect("demo JSON");
    json!({
        "caption": "Two-stage gating (A → B): the soma fires only when (b₁, b₂) coincide while segment A is in a plateau state.",
        "layout": {
            "columns": "minmax(175px, 220fr) minmax(280px, 540fr)",
            "views": { "schema": { "aspect_ratio": "218 / 272" }, "activity": { "aspect_ratio": "540 / 272" } }
        },
        "network": parse(include_str!("../../../assets/dpc-sequence1.network.json")),
        "views": {
            "schema": { "adapted": { "by": "dpc/neuron@1", "from": "/network" } },
            "nav": { "show": ["reverse", "pause", "reset", "plateau_ms"] }
        }
    })
}

/// `dpc`: the WebGPU explorer of dendritic plateau computation.
#[cfg(feature = "gpu")]
pub fn explorer_package() -> Package {
    use gizmo_components::gpu;
    Package::new("dpc", "Dendritic plateau explorer", env!("CARGO_PKG_VERSION"))
        .description("The dendritic plateau network explorer, drawn with WebGPU.")
        .view(gpu("main").prop("aspect_ratio", "16 / 9"))
        .component(NavBar::new("nav"))
        .with_demo(
            &json!({ "caption": "Exact continuous-time Dendritic Plateau Computation & TickTockTokens event simulator. Drag any input lane left/right to shift spike timing, drag a compartment lane to scrub the live playhead, or scroll to zoom the time axis." }).to_string(),
        )
        .gpu_engine(
            |_| Ok(crate::DpcGizmo::capabilities()),
            |_, gpu| Ok(Box::new(crate::DpcGizmo::new(gpu)) as Box<dyn Gizmo>),
        )
}

#[cfg(test)]
mod tests {
    use gizmo_package::GizmoPackage;

    #[test]
    fn the_demo_runs() {
        let p = super::svg_package();
        let inst = p.demo().unwrap();
        let issues = p.validate(&inst);
        assert!(issues.iter().all(|i| !i.is_error()), "{issues:?}");
        let files = p.generate(&inst).unwrap().files;
        let nav: serde_json::Value =
            serde_json::from_slice(&files["views/nav/controls.json"]).unwrap();
        let ids: Vec<&str> = nav["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["reverse", "pause", "reset", "plateau_ms"]);
        let mut g = p.create(&inst).unwrap();
        assert!(g.poll_view("schema", true).is_some());
    }

    #[test]
    fn a_broken_network_is_an_issue_at_it() {
        let p = super::svg_package();
        let mut inst = p.demo().unwrap();
        inst.set("/network/nodes", serde_json::json!(3)).unwrap();
        assert!(
            p.validate(&inst)
                .iter()
                .any(|i| i.is_error() && i.at == "/network")
        );
    }
}
