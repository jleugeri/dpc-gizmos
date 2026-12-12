//! Neuron morphology (`dpc/morphology@1`): compartments, their tree (`parent`), and input
//! synapses (`target`, `y_frac`). Drawn by [`crate::drawing::neuron_from_morphology`] and shared
//! with `dpc/dynamics@1` by compartment and input `id`.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

fn default_comp_color() -> [f32; 3] {
    [0.149, 0.635, 0.412]
}

fn default_input_color() -> [f32; 3] {
    [0.133, 0.773, 0.369]
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompartmentMorph {
    pub id: String,
    pub label: String,
    #[serde(default = "default_comp_color")]
    pub color: [f32; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(default)]
    pub is_soma: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pos: Option<[f32; 2]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMorph {
    pub id: String,
    pub label: String,
    #[serde(default = "default_input_color")]
    pub color: [f32; 3],
    pub target: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y_frac: Option<f32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Morphology {
    #[serde(default)]
    pub name: String,
    pub compartments: Vec<CompartmentMorph>,
    #[serde(default)]
    pub inputs: Vec<InputMorph>,
}

pub fn check_morphology(v: &Value) -> Result<Morphology, String> {
    let m: Morphology =
        serde_json::from_value(v.clone()).map_err(|e| format!("not a dpc morphology: {e}"))?;
    if m.compartments.is_empty() {
        return Err("the neuron has no compartments".into());
    }
    let mut comp_ids = HashSet::new();
    for c in &m.compartments {
        if c.id.trim().is_empty() {
            return Err("a compartment id cannot be empty".into());
        }
        if !comp_ids.insert(c.id.as_str()) {
            return Err(format!("duplicate compartment id `{}`", c.id));
        }
    }
    for c in &m.compartments {
        if let Some(p) = &c.parent {
            if p == &c.id {
                return Err(format!("compartment `{}` cannot be its own parent", c.id));
            }
            if !comp_ids.contains(p.as_str()) {
                return Err(format!(
                    "compartment `{}` references unknown parent `{p}`",
                    c.id
                ));
            }
        }
    }
    let mut input_ids = HashSet::new();
    for inp in &m.inputs {
        if inp.id.trim().is_empty() {
            return Err("an input id cannot be empty".into());
        }
        if !input_ids.insert(inp.id.as_str()) {
            return Err(format!("duplicate input id `{}`", inp.id));
        }
        if comp_ids.contains(inp.id.as_str()) {
            return Err(format!(
                "input `{}` shares an id with a compartment",
                inp.id
            ));
        }
        if !comp_ids.contains(inp.target.as_str()) {
            return Err(format!(
                "input `{}` targets unknown compartment `{}`",
                inp.id, inp.target
            ));
        }
    }
    Ok(m)
}

/// Starter morphology: Sequence A -> B (`seg_a` -> `soma`, 4 inputs).
pub fn example_morphology() -> Value {
    json!({
        "name": "Sequence A → B",
        "compartments": [
            { "id": "seg_a", "label": "Seg A", "color": [0.149, 0.635, 0.412], "parent": "soma", "is_soma": false },
            { "id": "soma", "label": "Soma", "color": [0.961, 0.62, 0.043], "is_soma": true }
        ],
        "inputs": [
            { "id": "syn_a1", "label": "a₁", "color": [0.133, 0.773, 0.369], "target": "seg_a", "y_frac": 0.25 },
            { "id": "syn_a2", "label": "a₂", "color": [0.082, 0.502, 0.239], "target": "seg_a", "y_frac": 0.75 },
            { "id": "syn_b1", "label": "b₁", "color": [0.753, 0.518, 0.988], "target": "soma", "y_frac": 0.25 },
            { "id": "syn_b2", "label": "b₂", "color": [0.576, 0.2, 0.918], "target": "soma", "y_frac": 0.75 }
        ]
    })
}
