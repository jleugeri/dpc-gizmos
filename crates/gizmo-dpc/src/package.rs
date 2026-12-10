//! The dpc gizmo parts (gizmos' `docs/packages.md`).
//!
//! A network (`dpc/network@1`) is the simulator's network (inputs, compartments, synapses) plus
//! `lane_keys`, the drawing's key for each timeline lane. [`DpcNetwork`] makes it a source any
//! gizmo can generate from, as a schematic is: the neuron drawing (`dpc/neuron@1`, `/network` →
//! `/views/schema`, [`crate::drawing`]) and, in a trace player, its simulation as a trace
//! (`dpc/simulate@1`, `/network` → `/trace`, [`crate::trace`]), simulated again in the page when a
//! reader drags input spikes or moves a knob. Its editor is the network editor
//! ([`NETWORK_EDITOR`]); with feature `editor` it comes with the component, so a Studio built
//! with it serves the editor itself.
//!
//! | Package | Blocks | Views |
//! |---|---|---|
//! | `dpc` (feature `gpu`) | `/views/nav` | the WebGPU explorer |

use gizmo_components::KEYED_SVG;
use std::sync::Arc;

use gizmo_package::{
    Adaptor, Block, Component, DrawFn, Editor, Instance, Interface, Issue, adaptor, live_adaptor,
};
use serde_json::Value;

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

/// The trace a network's simulation makes (`dpc/simulate@1`: `/network` → `/trace`): the input
/// spikes, the compartments' plateaus, the somatic spikes ([`crate::trace`]). Live: when a reader
/// drags input spikes in the page, the network is simulated again.
pub const SIMULATE: &str = "dpc/simulate@1";

/// The trace player's trace type (gizmo-player's `TRACE`).
const TRACE: &str = "player/trace@1";

/// A network as a source any gizmo can generate from, as a schematic is: the network block
/// (`/network`, optional; with the network editor), from which the drawing (`/views/schema`,
/// `dpc/neuron@1`) and, in a trace player, the trace (`/trace`, [`SIMULATE`]) are generated.
pub struct DpcNetwork {
    trace: bool,
    examples: bool,
}

impl DpcNetwork {
    /// The neuron drawing only (a gizmo without a trace).
    pub fn drawing() -> Self {
        Self {
            trace: false,
            examples: false,
        }
    }

    /// The drawing and the trace (the trace player).
    pub fn drawing_and_trace() -> Self {
        Self {
            trace: true,
            examples: false,
        }
    }

    /// … bringing the blog's four figures as examples (trace player only): where instances are
    /// made (Studio, `gizmo new`), not in a page's module.
    pub fn with_examples(mut self) -> Self {
        self.examples = self.trace;
        self
    }
}

/// The network a new network block starts with (when a gizmo first generates from one): the
/// sequence A → B.
pub fn example_network() -> Value {
    let doc: Value = serde_json::from_str(include_str!(
        "../../../instances/dpc-sequence1/instance.json"
    ))
    .expect("an example instance");
    doc["network"].clone()
}

/// The figures (dpc-gizmos' own instances): `(id, label, instance document)`.
pub fn examples() -> Vec<(String, String, Value)> {
    let doc = |s: &str| -> Value {
        let mut v: Value = serde_json::from_str(s).expect("an example instance");
        // The package sets its own.
        v.as_object_mut().expect("an object").remove("gizmo");
        v
    };
    [
        (
            "dpc-sequence1",
            "Dendritic sequence A → B",
            include_str!("../../../instances/dpc-sequence1/instance.json"),
        ),
        (
            "dpc-sequence2",
            "Dendritic sequence A → B → C",
            include_str!("../../../instances/dpc-sequence2/instance.json"),
        ),
        (
            "dpc-coincidence1",
            "Dendritic coincidence, at the soma",
            include_str!("../../../instances/dpc-coincidence1/instance.json"),
        ),
        (
            "dpc-coincidence2",
            "Dendritic coincidence, in a segment",
            include_str!("../../../instances/dpc-coincidence2/instance.json"),
        ),
    ]
    .into_iter()
    .map(|(id, label, s)| (id.to_string(), label.to_string(), doc(s)))
    .collect()
}

fn neuron_drawing(net: &serde_json::Value) -> Result<serde_json::Value, Vec<Issue>> {
    crate::drawing::neuron(net)
        .map(crate::drawing::Neuron::keyed_svg)
        .map_err(|e| vec![Issue::error("", e)])
}

impl Component for DpcNetwork {
    fn blocks(&self) -> Vec<Block> {
        vec![
            Block::opaque("/network", NETWORK, "Network")
                .optional()
                .default_value(example_network()),
        ]
    }

    fn examples(&self) -> Vec<(String, String, Value)> {
        if self.examples {
            examples()
        } else {
            Vec::new()
        }
    }

    fn validate(&self, inst: &Instance, _iface: &Interface, issues: &mut Vec<Issue>) {
        if let Some(net) = inst.get("/network")
            && let Err(e) = crate::trace::check(net)
        {
            issues.push(Issue::error("/network", e));
        }
    }

    fn editors(&self) -> Vec<Editor> {
        if cfg!(feature = "editor") {
            vec![NETWORK_EDITOR]
        } else {
            Vec::new()
        }
    }

    fn drawings(&self) -> Vec<(String, DrawFn)> {
        vec![(
            "neuron".into(),
            Arc::new(|net: &serde_json::Value| crate::drawing::neuron(net).map(|d| d.svg)),
        )]
    }

    fn adaptors(&self) -> Vec<(String, String, Arc<dyn Adaptor>)> {
        let mut out: Vec<(String, String, Arc<dyn Adaptor>)> = vec![(
            "/views/schema".into(),
            "/network".into(),
            Arc::new(adaptor("dpc/neuron@1", NETWORK, KEYED_SVG, |net, _| {
                neuron_drawing(net)
            })),
        )];
        if self.trace {
            out.push((
                "/trace".into(),
                "/network".into(),
                Arc::new(live_adaptor(
                    SIMULATE,
                    NETWORK,
                    TRACE,
                    |net, _| {
                        let t = crate::trace::simulate_trace(net)
                            .map_err(|e| vec![Issue::error("", e)])?;
                        Ok(serde_json::to_value(t).expect("a trace serializes"))
                    },
                    crate::trace::feedback,
                    crate::trace::knobs,
                )),
            ));
        }
        out
    }
}

/// `dpc`: the WebGPU explorer of dendritic plateau computation.
#[cfg(feature = "gpu")]
pub fn explorer_package() -> gizmo_package::Package {
    use gizmo_components::{NavBar, gpu};
    use gizmo_core::Gizmo;
    use gizmo_package::Package;
    use serde_json::json;
    Package::new("dpc", "Dendritic plateau explorer", env!("CARGO_PKG_VERSION"))
        .description("The dendritic plateau network explorer, drawn with WebGPU.")
        .view(gpu("main").prop("aspect_ratio", "16 / 9"))
        .component(NavBar::new("nav"))
        .with_example(
            "explorer",
            "The explorer",
            json!({ "caption": "Exact continuous-time Dendritic Plateau Computation & TickTockTokens event simulator. Drag any input lane left/right to shift spike timing, drag a compartment lane to scrub the live playhead, or scroll to zoom the time axis." }),
        )
        .gpu_engine(
            |_| Ok(crate::DpcGizmo::capabilities()),
            |_, gpu| Ok(Box::new(crate::DpcGizmo::new(gpu)) as Box<dyn Gizmo>),
        )
}

#[cfg(test)]
mod tests {
    use gizmo_package::{GizmoPackage, Instance};
    use serde_json::Value;

    fn player() -> gizmo_package::Package {
        gizmo_player::package::trace_player()
            .component(super::DpcNetwork::drawing_and_trace().with_examples())
    }

    /// The somatic spikes the timeline marks.
    fn spikes(patch: Option<String>) -> usize {
        let v: Value = serde_json::from_str(&patch.unwrap()).unwrap();
        v["scene"]["marks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| {
                m["id"]
                    .as_str()
                    .is_some_and(|id| id.starts_with("marker:spike"))
            })
            .count()
    }

    #[test]
    fn the_figures_are_trace_player_examples_and_run_as_pages_do() {
        let p = player();
        let ids: Vec<String> = p.manifest().examples.into_iter().map(|e| e.id).collect();
        assert_eq!(
            ids,
            [
                "inverter",
                "dpc-sequence1",
                "dpc-sequence2",
                "dpc-coincidence1",
                "dpc-coincidence2"
            ]
        );
        // As the old dpc-svg engine had them: somatic spikes per figure.
        let fires = [
            ("dpc-sequence1", 2),
            ("dpc-sequence2", 2),
            ("dpc-coincidence1", 2),
            ("dpc-coincidence2", 0),
        ];
        for (id, n) in fires {
            let inst = p.example(id).unwrap();
            let issues = p.validate(&inst);
            assert!(issues.iter().all(|i| !i.is_error()), "{id}: {issues:?}");
            let files = p.generate(&inst).unwrap().files;
            let page: Value = serde_json::from_slice(&files["instance.json"]).unwrap();
            assert_eq!(page["live"]["/trace"], super::SIMULATE, "{id}");
            // The knobs it shows are the simulation's.
            let nav: Value = serde_json::from_slice(&files["views/nav/controls.json"]).unwrap();
            let shown: Vec<&str> = nav["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["id"].as_str().unwrap())
                .collect();
            let wanted: Vec<&str> = inst.doc["views"]["nav"]["show"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s.as_str().unwrap())
                .collect();
            assert_eq!(shown, wanted, "{id}");
            let mut g = p.create(&Instance::from_doc(page)).unwrap();
            assert_eq!(
                spikes(g.poll_view("activity", true)),
                n,
                "{id}: somatic spikes"
            );
            assert!(g.poll_view("schema", true).is_some());
        }
    }

    #[test]
    fn reversed_or_with_a_short_plateau_the_sequence_is_silent() {
        let p = player();
        let mut g = p.create(&p.example("dpc-sequence1").unwrap()).unwrap();
        g.action("reverse");
        assert_eq!(spikes(g.poll_view("activity", true)), 0, "B then A");
        g.action("reset");
        assert!(spikes(g.poll_view("activity", true)) > 0);
        g.set_ui_value(crate::trace::PLATEAU, 15.0);
        assert_eq!(
            spikes(g.poll_view("activity", true)),
            0,
            "A's plateau is over"
        );
    }

    /// A gizmo generating its drawing from a new network block gets a working one (the block's
    /// start value), not an empty one the simulator rejects.
    #[test]
    fn a_new_network_block_draws_and_simulates() {
        let p = player();
        let spec = p.manifest().block("/network").unwrap().clone();
        let net = spec.default.unwrap();
        assert!(crate::drawing::neuron(&net).is_ok());
        assert!(crate::trace::simulate_trace(&net).is_ok());
    }

    #[test]
    fn a_broken_network_is_an_issue_at_it() {
        let p = player();
        let mut inst = p.example("dpc-sequence1").unwrap();
        inst.set("/network/nodes", serde_json::json!(3)).unwrap();
        assert!(
            p.validate(&inst)
                .iter()
                .any(|i| i.is_error() && i.at == "/network")
        );
    }
}
