//! A network's simulation as a trace (`gizmo_timeline::TraceSet`), for the trace player: one
//! channel per timeline lane, named by the network's `lane_keys` (the drawing's keys), so the same
//! network makes the neuron drawing and the trace that drives it.
//!
//! - an input's lane: its spikes, as events (readers may drag them);
//! - a compartment's lane: its plateaus (the soma's: its spikes), as intervals;
//! - a marker at each somatic spike.
//!
//! [`feedback`] takes a reader's edit of the trace (moved input spikes) and the [`knobs`] (plateau
//! and PSP durations) back into the network, so the page simulates it again
//! ([`gizmo_package::live_adaptor`]).

use std::collections::BTreeMap;

use gizmo_core::ParamSpec;
use gizmo_timeline::{StopMarker, TraceChannel, TraceKind, TraceSet};
use serde_json::Value;

use crate::sim::{DpcNetwork, PulseKind, simulate};

/// The network block's simulator part and its lanes' keys (the rest of the block is ignored).
#[derive(serde::Deserialize)]
struct NetworkBlock {
    #[serde(flatten)]
    network: DpcNetwork,
    #[serde(default)]
    lane_keys: Vec<String>,
}

fn parse(v: &Value) -> Result<NetworkBlock, String> {
    serde_json::from_value(v.clone()).map_err(|e| format!("not a dpc network: {e}"))
}

/// Whether `v` is a network the simulator takes (else what is wrong).
pub fn check(v: &Value) -> Result<(), String> {
    parse(v).map(|_| ())
}

/// Lane `lane`'s channel id: its key in the drawing, else `lane_<n>`.
fn lane_id(keys: &[String], lane: usize) -> String {
    keys.get(lane)
        .filter(|k| !k.is_empty())
        .cloned()
        .unwrap_or_else(|| format!("lane_{lane}"))
}

fn rgba(c: [f32; 3]) -> [f32; 4] {
    [c[0], c[1], c[2], 1.0]
}

/// Simulate the network block `v` and record it as a trace (in ms).
pub fn simulate_trace(v: &Value) -> Result<TraceSet, String> {
    let NetworkBlock {
        mut network,
        lane_keys,
    } = parse(v)?;
    let dur = network.sim_duration_ms.max(1.0);
    for inp in &mut network.inputs {
        inp.spikes = Some(inp.resolved_spikes(dur));
    }
    let res = simulate(&network);

    // No sampled channels: every lane holds times (input spikes, plateaus).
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
            });
        } else if let Some(node) = network.nodes.iter().find(|n| n.lane == lane) {
            // Its plateaus (the soma's: its spikes), as intervals: filled bars.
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

/// The sliders a reader gets for a network: the dendrites' plateau duration and the synapses'
/// PSP duration, starting at the network's (its first dendrite's, its first synapse's).
pub fn knobs(source: &Value) -> Vec<ParamSpec> {
    let Ok(block) = parse(source) else {
        return Vec::new();
    };
    let net = &block.network;
    let mut out = Vec::new();
    if let Some(d) = net
        .nodes
        .iter()
        .find(|n| !n.is_soma)
        .map(|n| n.plateau_duration)
    {
        out.push(ParamSpec::float(
            PLATEAU, "Plateau", 15.0, 220.0, 5.0, "ms", d,
        ));
    }
    if let Some(d) = net.synapses.first().map(|s| s.psp_duration) {
        out.push(ParamSpec::float(PSP, "PSP", 1.0, 15.0, 0.5, "ms", d));
    }
    out
}

/// [`knobs`]' ids.
pub const PLATEAU: &str = "plateau_ms";
pub const PSP: &str = "psp_ms";

/// The network block `source` with the input spikes of the trace `edited` (a reader moved
/// them), each input taking the events of its lane's channel, and the [`knobs`]' values.
pub fn feedback(
    source: &Value,
    edited: &Value,
    knobs: &BTreeMap<String, f32>,
) -> Result<Value, String> {
    let block = parse(source)?;
    let trace: TraceSet = serde_json::from_value(edited.clone()).map_err(|e| e.to_string())?;
    let mut out = source.clone();
    let inputs = out
        .get_mut("inputs")
        .and_then(Value::as_array_mut)
        .ok_or("the network has no inputs")?;
    for (i, inp) in block.network.inputs.iter().enumerate() {
        let id = lane_id(&block.lane_keys, inp.lane);
        if let Some(ch) = trace
            .channels
            .iter()
            .find(|c| c.id == id && c.kind == TraceKind::Events)
        {
            inputs[i]["spikes"] = serde_json::json!(ch.events);
        }
    }
    let set_all =
        |out: &mut Value, list: &str, field: &str, v: f32, keep: &dyn Fn(&Value) -> bool| {
            for item in out
                .get_mut(list)
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                if keep(item) {
                    item[field] = serde_json::json!(v);
                }
            }
        };
    if let Some(&v) = knobs.get(PLATEAU) {
        let dendrite = |n: &Value| !n["is_soma"].as_bool().unwrap_or(false);
        set_all(&mut out, "nodes", "plateau_duration", v, &dendrite);
    }
    if let Some(&v) = knobs.get(PSP) {
        set_all(&mut out, "synapses", "psp_duration", v, &|_| true);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sequence() -> Value {
        let doc: Value = serde_json::from_str(include_str!(
            "../../../instances/dpc-sequence1/instance.json"
        ))
        .unwrap();
        doc["network"].clone()
    }

    fn soma_spikes(t: &TraceSet) -> usize {
        t.markers.len()
    }

    #[test]
    fn the_sequence_fires_in_order_and_not_reversed() {
        let net = sequence();
        let t = simulate_trace(&net).unwrap();
        let ids: Vec<&str> = t.channels.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(
            ids,
            ["syn_a1", "syn_a2", "seg_a", "syn_b1", "syn_b2", "soma"]
        );
        assert_eq!(t.channels[0].kind, TraceKind::Events);
        assert!(!t.channels[0].events.is_empty());
        assert!(soma_spikes(&t) > 0, "A then B: the soma fires");
        // A reader moves the b inputs before the a inputs: taken back into the network and
        // simulated again, the soma stays silent.
        let mut edited = t.clone();
        for c in &mut edited.channels {
            match c.id.as_str() {
                "syn_b1" | "syn_b2" => c.events.iter_mut().for_each(|e| *e -= 60.0),
                "syn_a1" | "syn_a2" => c.events.iter_mut().for_each(|e| *e += 60.0),
                _ => {}
            }
        }
        let back = feedback(
            &net,
            &serde_json::to_value(&edited).unwrap(),
            &BTreeMap::new(),
        )
        .unwrap();
        assert_eq!(
            back["inputs"][0]["spikes"][0],
            serde_json::json!(edited.channels[0].events[0])
        );
        let again = simulate_trace(&back).unwrap();
        assert_eq!(soma_spikes(&again), 0, "B then A: no spike");
    }

    #[test]
    fn a_short_plateau_silences_the_sequence() {
        let net = sequence();
        let ids: Vec<String> = knobs(&net).into_iter().map(|k| k.id).collect();
        assert_eq!(ids, [PLATEAU, PSP]);
        let t = serde_json::to_value(simulate_trace(&net).unwrap()).unwrap();
        let with = |v: f32| {
            let knobs = BTreeMap::from([(PLATEAU.to_string(), v)]);
            soma_spikes(&simulate_trace(&feedback(&net, &t, &knobs).unwrap()).unwrap())
        };
        assert!(with(150.0) > 0);
        // B comes ~60 ms after A: a 15 ms plateau is over by then.
        assert_eq!(with(15.0), 0);
    }
}
