//! Simulation dynamics (`dpc/dynamics@1`) -> `TraceSet` (`player/trace@1`).
//!
//! Works standalone (for example with a hand-drawn SVG) or paired with `dpc/morphology@1`
//! (compartments and inputs come from `/morphology`, merged by `id` with `/dynamics`).

use std::collections::{BTreeMap, HashMap};

use gizmo_core::ParamSpec;
use gizmo_timeline::{StopMarker, TraceChannel, TraceDrag, TraceKind, TraceSet};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::morphology::check_morphology;
use crate::sim::{DpcNetwork, InputDef, NodeDef, PulseKind, SynSource, SynapseDef, simulate};

fn default_dur() -> f32 {
    500.0
}

fn default_comp_color() -> [f32; 3] {
    [0.149, 0.635, 0.412]
}

fn default_input_color() -> [f32; 3] {
    [0.133, 0.773, 0.369]
}

fn default_syn_thresh() -> f32 {
    2.0
}

fn default_plateau() -> f32 {
    100.0
}

fn default_conductance() -> f32 {
    1.0
}

fn default_weight() -> f32 {
    1.0
}

fn default_psp() -> f32 {
    3.0
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DynamicInput {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<[f32; 3]>,
    pub first_ms: f32,
    pub isi_ms: f32,
    pub duration_ms: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spikes: Option<Vec<f32>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DynamicCompartment {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<[f32; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    pub is_soma: bool,
    #[serde(default = "default_syn_thresh")]
    pub syn_threshold: f32,
    pub branch_threshold: f32,
    pub inh_threshold: f32,
    #[serde(default = "default_plateau")]
    pub plateau_duration: f32,
    #[serde(default = "default_conductance")]
    pub conductance: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DynamicSynapse {
    pub from: String,
    pub to: String,
    #[serde(default = "default_weight")]
    pub weight: f32,
    #[serde(default = "default_psp")]
    pub psp_duration: f32,
    pub delay_ms: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Dynamics {
    #[serde(default = "default_dur")]
    pub sim_duration_ms: f32,
    pub inputs: Vec<DynamicInput>,
    pub compartments: Vec<DynamicCompartment>,
    pub synapses: Vec<DynamicSynapse>,
    pub lanes: Vec<String>,
}

fn parse_dynamics(v: &Value) -> Result<Dynamics, String> {
    serde_json::from_value(v.clone()).map_err(|e| format!("not a dpc simulation: {e}"))
}

/// Resolve `dpc/dynamics@1` (optionally paired with `dpc/morphology@1`) into a `DpcNetwork` and
/// ordered `lane_keys`.
pub fn resolve_network(
    dyn_val: &Value,
    morph_val: Option<&Value>,
) -> Result<(DpcNetwork, Vec<String>), String> {
    let dyn_cfg = parse_dynamics(dyn_val)?;
    let dur = dyn_cfg.sim_duration_ms.max(1.0);
    let dyn_inps: HashMap<&str, &DynamicInput> = dyn_cfg
        .inputs
        .iter()
        .map(|i| (i.id.as_str(), i))
        .collect();
    let dyn_comps: HashMap<&str, &DynamicCompartment> = dyn_cfg
        .compartments
        .iter()
        .map(|c| (c.id.as_str(), c))
        .collect();

    struct CompSpec {
        id: String,
        label: String,
        color: [f32; 3],
        parent: Option<String>,
        is_soma: bool,
    }
    struct InpSpec {
        id: String,
        label: String,
        color: [f32; 3],
        target: Option<String>,
    }

    let (name, comp_specs, inp_specs): (String, Vec<CompSpec>, Vec<InpSpec>) =
        if let Some(mv) = morph_val {
            let m = check_morphology(mv)?;
            (
                if m.name.is_empty() {
                    "DPC".into()
                } else {
                    m.name
                },
                m.compartments
                    .into_iter()
                    .map(|c| CompSpec {
                        id: c.id,
                        label: c.label,
                        color: c.color,
                        parent: c.parent,
                        is_soma: c.is_soma,
                    })
                    .collect(),
                m.inputs
                    .into_iter()
                    .map(|i| InpSpec {
                        id: i.id,
                        label: i.label,
                        color: i.color,
                        target: Some(i.target),
                    })
                    .collect(),
            )
        } else {
            if dyn_cfg.compartments.is_empty() {
                return Err("the simulation has no compartments".into());
            }
            (
                "DPC".into(),
                dyn_cfg
                    .compartments
                    .iter()
                    .map(|c| CompSpec {
                        id: c.id.clone(),
                        label: c.label.clone().unwrap_or_else(|| c.id.clone()),
                        color: c.color.unwrap_or_else(default_comp_color),
                        parent: c.parent.clone(),
                        is_soma: c.is_soma,
                    })
                    .collect(),
                dyn_cfg
                    .inputs
                    .iter()
                    .map(|i| InpSpec {
                        id: i.id.clone(),
                        label: i.label.clone().unwrap_or_else(|| i.id.clone()),
                        color: i.color.unwrap_or_else(default_input_color),
                        target: None,
                    })
                    .collect(),
            )
        };

    // Deterministic lane order: explicit `dyn_cfg.lanes` first, then any remaining ids.
    let mut all_ids: Vec<String> = inp_specs
        .iter()
        .map(|i| i.id.clone())
        .chain(comp_specs.iter().map(|c| c.id.clone()))
        .collect();
    let mut lane_keys: Vec<String> = dyn_cfg
        .lanes
        .iter()
        .filter(|id| all_ids.contains(id))
        .cloned()
        .collect();
    for id in all_ids.drain(..) {
        if !lane_keys.contains(&id) {
            lane_keys.push(id);
        }
    }
    let lane_of = |id: &str| lane_keys.iter().position(|k| k == id).unwrap_or(0);

    let comp_idx: HashMap<&str, usize> = comp_specs
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.as_str(), i))
        .collect();
    let inp_idx: HashMap<&str, usize> = inp_specs
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.as_str(), i))
        .collect();

    let mut inputs = Vec::with_capacity(inp_specs.len());
    for spec in &inp_specs {
        let d = dyn_inps.get(spec.id.as_str()).copied();
        let mut def = InputDef {
            label: d
                .and_then(|x| x.label.clone())
                .unwrap_or_else(|| spec.label.clone()),
            color: d.and_then(|x| x.color).unwrap_or(spec.color),
            first_ms: d.map(|x| x.first_ms).unwrap_or(50.0),
            isi_ms: d.map(|x| x.isi_ms).unwrap_or(0.0),
            duration_ms: d.map(|x| x.duration_ms).unwrap_or(dur),
            lane: lane_of(&spec.id),
            schematic_x: 0.0,
            spikes: d.and_then(|x| x.spikes.clone()),
        };
        def.spikes = Some(def.resolved_spikes(dur));
        inputs.push(def);
    }

    let mut nodes = Vec::with_capacity(comp_specs.len());
    for spec in &comp_specs {
        let d = dyn_comps.get(spec.id.as_str()).copied();
        let parent = spec
            .parent
            .as_deref()
            .and_then(|p| comp_idx.get(p).copied());
        nodes.push(NodeDef {
            label: d
                .and_then(|x| x.label.clone())
                .unwrap_or_else(|| spec.label.clone()),
            color: d.and_then(|x| x.color).unwrap_or(spec.color),
            syn_threshold: d.map(|x| x.syn_threshold).unwrap_or(default_syn_thresh()),
            branch_threshold: d.map(|x| x.branch_threshold).unwrap_or(0.0),
            inh_threshold: d.map(|x| x.inh_threshold).unwrap_or(0.0),
            plateau_duration: d
                .map(|x| x.plateau_duration)
                .unwrap_or(if spec.is_soma { 5.0 } else { default_plateau() }),
            conductance: d.map(|x| x.conductance).unwrap_or(default_conductance()),
            parent,
            is_soma: spec.is_soma,
            lane: lane_of(&spec.id),
            schematic_x: 0.0,
        });
    }

    let mut synapses = Vec::new();
    // Explicit synapses from dynamics.
    for s in &dyn_cfg.synapses {
        let Some(&target) = comp_idx.get(s.to.as_str()) else {
            continue;
        };
        let source = if let Some(&i) = inp_idx.get(s.from.as_str()) {
            SynSource::Input(i)
        } else if let Some(&n) = comp_idx.get(s.from.as_str()) {
            SynSource::Node(n)
        } else {
            continue;
        };
        synapses.push(SynapseDef {
            source,
            target,
            weight: s.weight,
            psp_duration: s.psp_duration,
            delay_ms: s.delay_ms,
        });
    }
    // When morphology defines an input->target that has no explicit entry in dynamics.synapses,
    // synthesize a default excitatory synapse so new synapses in Neuron simulate immediately.
    if morph_val.is_some() {
        for (i, spec) in inp_specs.iter().enumerate() {
            if let Some(t_id) = &spec.target
                && let Some(&target) = comp_idx.get(t_id.as_str())
            {
                let has = synapses
                    .iter()
                    .any(|s| s.source == SynSource::Input(i) && s.target == target);
                if !has {
                    synapses.push(SynapseDef {
                        source: SynSource::Input(i),
                        target,
                        weight: default_weight(),
                        psp_duration: default_psp(),
                        delay_ms: 0.0,
                    });
                }
            }
        }
    }

    let net = DpcNetwork {
        name,
        sim_duration_ms: dur,
        inputs,
        nodes,
        synapses,
        lane_count: lane_keys.len().max(1),
    };
    Ok((net, lane_keys))
}

fn lane_id(keys: &[String], lane: usize) -> String {
    keys.get(lane)
        .filter(|k| !k.is_empty())
        .cloned()
        .unwrap_or_else(|| format!("lane_{lane}"))
}

fn rgba(c: [f32; 3]) -> [f32; 4] {
    [c[0], c[1], c[2], 1.0]
}

/// Simulate `dynamics` (optionally backed by `morphology`) into a `TraceSet` (ms).
pub fn simulate_dynamics(dyn_val: &Value, morph_val: Option<&Value>) -> Result<TraceSet, String> {
    let (network, lane_keys) = resolve_network(dyn_val, morph_val)?;
    let dur = network.sim_duration_ms.max(1.0);
    let res = simulate(&network);
    let times = vec![0.0, dur];
    let lanes = network.lane_count.max(1);
    let mut channels = Vec::new();
    for lane in 0..lanes {
        let id = lane_id(&lane_keys, lane);
        if let Some(inp) = network.inputs.iter().find(|i| i.lane == lane) {
            channels.push(TraceChannel {
                id,
                label: inp.label.clone(),
                unit: String::new(),
                kind: TraceKind::Events,
                color: rgba(inp.color),
                y_range: None,
                samples: Vec::new(),
                events: inp.spikes.clone().unwrap_or_default(),
                spans: Vec::new(),
                look: Default::default(),
                drag: TraceDrag {
                    edges: true,
                    pulses: false,
                    trace: true,
                },
            });
        } else if let Some(node) = network.nodes.iter().find(|n| n.lane == lane) {
            let spans = res
                .pulses
                .iter()
                .filter(|p| {
                    p.lane == lane && matches!(p.kind, PulseKind::Plateau | PulseKind::SomaSpike)
                })
                .map(|p| [p.t_start, p.t_end])
                .collect();
            channels.push(TraceChannel {
                id,
                label: node.label.clone(),
                unit: String::new(),
                kind: TraceKind::Intervals,
                color: rgba(node.color),
                y_range: Some([0.0, 1.0]),
                samples: Vec::new(),
                events: Vec::new(),
                spans,
                look: Default::default(),
                drag: Default::default(),
            });
        }
    }

    let markers = res
        .pulses
        .iter()
        .filter(|p| p.kind == PulseKind::SomaSpike)
        .enumerate()
        .map(|(k, p)| StopMarker {
            id: format!("spike_{}", k + 1),
            label: format!("Spike {}", k + 1),
            t: p.t_start,
            stop: true,
            color: Some(rgba(p.color)),
            caption: None,
        })
        .collect();

    Ok(TraceSet {
        time_unit: "ms".into(),
        t_min: 0.0,
        t_max: dur,
        times,
        channels,
        markers,
    })
}

pub const PLATEAU: &str = "plateau_ms";
pub const PSP: &str = "psp_ms";

/// Reader sliders for `dpc/dynamics@1`.
pub fn knobs_dynamics(source: &Value) -> Vec<ParamSpec> {
    let Ok(cfg) = parse_dynamics(source) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(d) = cfg
        .compartments
        .iter()
        .find(|n| !n.is_soma)
        .map(|n| n.plateau_duration)
    {
        out.push(ParamSpec::float(
            PLATEAU, "Plateau", 15.0, 220.0, 5.0, "ms", d,
        ));
    }
    if let Some(d) = cfg.synapses.first().map(|s| s.psp_duration) {
        out.push(ParamSpec::float(PSP, "PSP", 1.0, 15.0, 0.5, "ms", d));
    }
    out
}

/// Apply reader timeline edits + knob values back onto `dpc/dynamics@1`.
pub fn feedback_dynamics(
    source: &Value,
    edited: &Value,
    knobs: &BTreeMap<String, f32>,
) -> Result<Value, String> {
    let mut cfg = parse_dynamics(source)?;
    let trace: TraceSet = serde_json::from_value(edited.clone()).map_err(|e| e.to_string())?;
    for ch in &trace.channels {
        if ch.kind != TraceKind::Events {
            continue;
        }
        if let Some(inp) = cfg.inputs.iter_mut().find(|i| i.id == ch.id) {
            inp.spikes = Some(ch.events.clone());
        } else {
            cfg.inputs.push(DynamicInput {
                id: ch.id.clone(),
                duration_ms: cfg.sim_duration_ms,
                spikes: Some(ch.events.clone()),
                ..Default::default()
            });
        }
    }
    if let Some(&v) = knobs.get(PLATEAU) {
        for c in &mut cfg.compartments {
            if !c.is_soma {
                c.plateau_duration = v;
            }
        }
    }
    if let Some(&v) = knobs.get(PSP) {
        for s in &mut cfg.synapses {
            s.psp_duration = v;
        }
    }
    serde_json::to_value(cfg).map_err(|e| e.to_string())
}

/// Starter `dpc/dynamics@1` matching `example_morphology()` (Sequence A -> B).
pub fn example_dynamics() -> Value {
    json!({
        "sim_duration_ms": 500.0,
        "lanes": ["syn_a1", "syn_a2", "seg_a", "syn_b1", "syn_b2", "soma"],
        "inputs": [
            { "id": "syn_a1", "first_ms": 39.0, "isi_ms": 150.0, "duration_ms": 500.0 },
            { "id": "syn_a2", "first_ms": 40.0, "isi_ms": 100.0, "duration_ms": 500.0 },
            { "id": "syn_b1", "first_ms": 99.0, "isi_ms": 150.0, "duration_ms": 500.0 },
            { "id": "syn_b2", "first_ms": 100.0, "isi_ms": 100.0, "duration_ms": 500.0 }
        ],
        "compartments": [
            {
                "id": "seg_a",
                "syn_threshold": 2.0,
                "branch_threshold": 0.0,
                "plateau_duration": 100.0,
                "is_soma": false
            },
            {
                "id": "soma",
                "syn_threshold": 2.0,
                "branch_threshold": 1.0,
                "plateau_duration": 5.0,
                "is_soma": true
            }
        ],
        "synapses": [
            { "from": "syn_a1", "to": "seg_a", "weight": 1.0, "psp_duration": 3.0 },
            { "from": "syn_a2", "to": "seg_a", "weight": 1.0, "psp_duration": 3.0 },
            { "from": "syn_b1", "to": "soma", "weight": 1.0, "psp_duration": 3.0 },
            { "from": "syn_b2", "to": "soma", "weight": 1.0, "psp_duration": 3.0 }
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::morphology::example_morphology;

    #[test]
    fn sequence_fires_in_order_and_silences_when_reversed_or_short_plateau() {
        let morph = example_morphology();
        let dyn_val = example_dynamics();
        let t = simulate_dynamics(&dyn_val, Some(&morph)).unwrap();
        let ids: Vec<&str> = t.channels.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(
            ids,
            ["syn_a1", "syn_a2", "seg_a", "syn_b1", "syn_b2", "soma"]
        );
        assert!(t.channels[0].drag.edges && t.channels[0].drag.trace);
        assert!(t.markers.len() == 2, "A then B: soma fires twice");

        let mut edited = t.clone();
        for c in &mut edited.channels {
            match c.id.as_str() {
                "syn_b1" | "syn_b2" => c.events.iter_mut().for_each(|e| *e -= 60.0),
                "syn_a1" | "syn_a2" => c.events.iter_mut().for_each(|e| *e += 60.0),
                _ => {}
            }
        }
        let back = feedback_dynamics(
            &dyn_val,
            &serde_json::to_value(&edited).unwrap(),
            &BTreeMap::new(),
        )
        .unwrap();
        let again = simulate_dynamics(&back, Some(&morph)).unwrap();
        assert_eq!(again.markers.len(), 0, "B then A: silent");

        let knobs = BTreeMap::from([(PLATEAU.to_string(), 15.0)]);
        let short = feedback_dynamics(
            &dyn_val,
            &serde_json::to_value(&t).unwrap(),
            &knobs,
        )
        .unwrap();
        assert_eq!(
            simulate_dynamics(&short, Some(&morph))
                .unwrap()
                .markers
                .len(),
            0
        );
    }
}
