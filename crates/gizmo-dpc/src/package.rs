//! The dpc gizmo parts (gizmos' `docs/packages.md`).
//!
//! Two generators:
//! - `dpc/morphology@1` (`/morphology`, optional): compartments, tree (`parent`), and input
//!   synapses. Produces `/views/schema` via `dpc/neuron@1` ([`crate::drawing`]).
//! - `dpc/dynamics@1` (`/dynamics`, optional, trace player): spike trains, thresholds, plateaus,
//!   synapse weights/PSPs, and lane order. Produces `/trace` via `dpc/simulate@1`
//!   ([`crate::trace`]), reading `/morphology` if present or standalone when absent.

use std::sync::Arc;

#[cfg(feature = "package")]
use gizmo_components::KEYED_SVG;
#[cfg(feature = "package")]
use gizmo_package::adaptor;
#[cfg(feature = "package")]
use gizmo_package::{Block, DrawFn, Instance, Interface};
use gizmo_package::{Adaptor, Component, Editor, Issue, live_adaptor};
use serde_json::Value;

/// Neuron morphology block type.
pub const MORPHOLOGY: &str = "dpc/morphology@1";

/// Simulation dynamics block type.
pub const DYNAMICS: &str = "dpc/dynamics@1";

/// The morphology editor (`editors/morphology/`).
pub const MORPHOLOGY_EDITOR: Editor = Editor {
    id: "dpc-morphology",
    label: "Neuron (dpc)",
    types: &[MORPHOLOGY],
    module: "editor.js",
};

/// The simulation dynamics editor (`editors/dynamics/`).
pub const DYNAMICS_EDITOR: Editor = Editor {
    id: "dpc-dynamics",
    label: "Simulation (dpc)",
    types: &[DYNAMICS],
    module: "editor.js",
};

/// The trace a simulation makes (`dpc/simulate@1`: `/dynamics` -> `/trace`).
pub const SIMULATE: &str = "dpc/simulate@1";

/// The trace player's trace type (gizmo-player's `TRACE`).
const TRACE: &str = "player/trace@1";

/// A DPC neuron + simulation as generators any gizmo can use.
pub struct DpcNetwork {
    #[cfg_attr(not(feature = "package"), allow(dead_code))]
    drawing: bool,
    trace: bool,
    examples: bool,
}

impl DpcNetwork {
    /// The neuron drawing only (a gizmo without a trace).
    pub fn drawing() -> Self {
        Self {
            drawing: true,
            trace: false,
            examples: false,
        }
    }

    /// Both the neuron drawing and the simulated trace (trace player).
    pub fn drawing_and_trace() -> Self {
        Self {
            drawing: true,
            trace: true,
            examples: false,
        }
    }

    /// Live trace simulation only, for published runtime modules (`export!(..., runtime)`).
    pub fn trace_only() -> Self {
        Self {
            drawing: false,
            trace: true,
            examples: false,
        }
    }

    /// Include the blog's four figures as examples (trace player only).
    pub fn with_examples(mut self) -> Self {
        self.examples = self.trace;
        self
    }
}

/// Starter morphology (Sequence A -> B).
#[cfg(feature = "package")]
pub fn example_morphology() -> Value {
    crate::morphology::example_morphology()
}

/// Starter dynamics (Sequence A -> B).
pub fn example_dynamics() -> Value {
    crate::trace::example_dynamics()
}

/// The figures (dpc-gizmos' own instances): `(id, label, instance document)`.
#[cfg(feature = "package")]
pub fn examples() -> Vec<(String, String, Value)> {
    let doc = |s: &str| -> Value {
        let mut v: Value = serde_json::from_str(s).expect("an example instance");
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

#[cfg(feature = "package")]
fn neuron_drawing(morph: &Value) -> Result<Value, Vec<Issue>> {
    crate::drawing::neuron(morph)
        .map(crate::drawing::Neuron::keyed_svg)
        .map_err(|e| vec![Issue::error("", e)])
}

impl Component for DpcNetwork {
    #[cfg(feature = "package")]
    fn blocks(&self) -> Vec<Block> {
        let mut out = Vec::new();
        if self.drawing {
            out.push(
                Block::opaque("/morphology", MORPHOLOGY, "Neuron")
                    .optional()
                    .default_value(example_morphology()),
            );
        }
        if self.trace {
            out.push(
                Block::opaque("/dynamics", DYNAMICS, "Simulation")
                    .optional()
                    .default_value(example_dynamics()),
            );
        }
        out
    }

    #[cfg(feature = "package")]
    fn examples(&self) -> Vec<(String, String, Value)> {
        if self.examples {
            return examples();
        }
        Vec::new()
    }

    #[cfg(feature = "package")]
    fn validate(&self, inst: &Instance, _iface: &Interface, issues: &mut Vec<Issue>) {
        if self.drawing
            && let Some(m) = inst.get("/morphology")
            && let Err(e) = crate::morphology::check_morphology(m)
        {
            issues.push(Issue::error("/morphology", e));
        }
        if let Some(d) = inst.get("/dynamics")
            && let Err(e) = crate::trace::resolve_network(d, inst.get("/morphology"))
        {
            issues.push(Issue::error("/dynamics", e));
        }
    }

    #[cfg(feature = "package")]
    fn editors(&self) -> Vec<Editor> {
        if !cfg!(feature = "editor") {
            return Vec::new();
        }
        let mut out = Vec::new();
        if self.drawing {
            out.push(MORPHOLOGY_EDITOR);
        }
        if self.trace {
            out.push(DYNAMICS_EDITOR);
        }
        out
    }

    #[cfg(feature = "package")]
    fn drawings(&self) -> Vec<(String, DrawFn)> {
        if self.drawing {
            return vec![(
                "morphology".into(),
                Arc::new(|v: &Value| crate::drawing::neuron(v).map(|d| d.svg)),
            )];
        }
        Vec::new()
    }

    fn adaptors(&self) -> Vec<(String, String, Arc<dyn Adaptor>)> {
        let mut out: Vec<(String, String, Arc<dyn Adaptor>)> = Vec::new();
        #[cfg(feature = "package")]
        if self.drawing {
            out.push((
                "/views/schema".into(),
                "/morphology".into(),
                Arc::new(adaptor("dpc/neuron@1", MORPHOLOGY, KEYED_SVG, |m, _| {
                    neuron_drawing(m)
                })),
            ));
        }
        if self.trace {
            out.push((
                "/trace".into(),
                "/dynamics".into(),
                Arc::new(live_adaptor(
                    SIMULATE,
                    DYNAMICS,
                    TRACE,
                    |d, inst| {
                        let t = crate::trace::simulate_dynamics(d, inst.get("/morphology"))
                            .map_err(|e| vec![Issue::error("", e)])?;
                        Ok(serde_json::to_value(t).expect("a trace serializes"))
                    },
                    crate::trace::feedback_dynamics,
                    crate::trace::knobs_dynamics,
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
    use serde_json::{Value, json};

    fn player() -> gizmo_package::Package {
        gizmo_player::package::trace_player()
            .component(super::DpcNetwork::drawing_and_trace().with_examples())
    }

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
            let kf = std::str::from_utf8(&files["views/schema/keyframes.json"]).unwrap();
            g.configure_view("schema", kf).unwrap();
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

    #[test]
    fn morphology_and_dynamics_pair_together_and_new_inputs_simulate() {
        let p = player();
        let mut inst = p.blank();
        inst.set("/morphology", super::example_morphology()).unwrap();
        inst.set("/dynamics", super::example_dynamics()).unwrap();
        inst.set(
            "/views/schema",
            json!({ "adapted": { "by": "dpc/neuron@1", "from": "/morphology" } }),
        )
        .unwrap();
        inst.set(
            "/trace",
            json!({ "adapted": { "by": "dpc/simulate@1", "from": "/dynamics" } }),
        )
        .unwrap();
        // Add a new input in /morphology without touching /dynamics: it flows into /trace.
        let mut morph = super::example_morphology();
        morph["inputs"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "id": "syn_extra", "label": "e₁", "target": "soma", "y_frac": 0.5 }));
        inst.set("/morphology", morph).unwrap();
        let issues = p.validate(&inst);
        assert!(issues.iter().all(|i| !i.is_error()), "{issues:?}");
        let resolved = p.resolve(&inst).unwrap();
        let channels = resolved.doc["trace"]["channels"].as_array().unwrap();
        assert!(channels.iter().any(|c| c["id"] == "syn_extra"));
    }

    #[test]
    fn broken_morphology_or_dynamics_reports_issue_at_its_block() {
        let p = player();
        let mut inst = p.example("dpc-sequence1").unwrap();
        inst.set("/dynamics/compartments", json!(3)).unwrap();
        assert!(
            p.validate(&inst)
                .iter()
                .any(|i| i.is_error() && i.at == "/dynamics")
        );
        let mut inst2 = p.example("dpc-sequence1").unwrap();
        inst2.doc.as_object_mut().unwrap().remove("dynamics");
        inst2
            .set(
                "/trace",
                json!({ "time_unit": "ms", "t_min": 0.0, "t_max": 1.0, "times": [], "channels": [] }),
            )
            .unwrap();
        inst2.set("/morphology", json!({ "compartments": [] })).unwrap();
        assert!(
            p.validate(&inst2)
                .iter()
                .any(|i| i.is_error() && i.at == "/morphology")
        );
    }
}
