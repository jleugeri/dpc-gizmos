//! The neuron of a morphology (`dpc/morphology@1`) or legacy network (`dpc/network@1`), drawn
//! as a keyed SVG (`gizmo/keyed-svg@1`) for both the Neuron editor and a gizmo's drawing.
//!
//! Element ids: `n<i>-body|glow|label|neck|gate|gated` per compartment (`data-comp="<id>"`),
//! `s<k>-wire|dot|label` per input synapse (`data-input="<id>"`), `axon-path`, `axon-tip`.

use std::collections::HashMap;
use std::fmt::Write;

use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::morphology::{Morphology, check_morphology};
use crate::sim::{DpcNetwork, SynSource};

#[derive(Deserialize)]
struct Config {
    #[serde(flatten)]
    network: DpcNetwork,
    #[serde(default)]
    lane_keys: Vec<String>,
}

/// A drawing and its keyframes: a `gizmo/keyed-svg@1` value's parts.
#[derive(Debug)]
pub struct Neuron {
    pub svg: String,
    pub keyframes: Value,
}

impl Neuron {
    /// As a `gizmo/keyed-svg@1` value.
    pub fn keyed_svg(self) -> Value {
        json!({ "svg": self.svg, "keyframes": self.keyframes })
    }
}

const LEFT: f64 = 44.0;
const COL: f64 = 64.0;
const ROW: f64 = 116.0;
const SEG_W: f64 = 34.0;
const SEG_H: f64 = 86.0;
const SOMA_R: f64 = 25.0;
const TOP: f64 = 24.0;

const IDLE_FILL: [f64; 3] = [0.827, 0.843, 0.812];
const INK: [f64; 3] = [0.118, 0.161, 0.231];
const WIRE: [f64; 3] = [0.58, 0.639, 0.722];
const MUTED: [f64; 3] = [0.392, 0.455, 0.545];
const NECK: [f64; 3] = [0.533, 0.541, 0.522];
const AXON: [f64; 3] = [0.6, 0.6, 0.6];
const WHITE: [f64; 3] = [1.0, 1.0, 1.0];

fn rgba(c: [f64; 3]) -> Value {
    json!([r(c[0]), r(c[1]), r(c[2]), 1.0])
}

fn scale(c: [f64; 3], k: f64) -> [f64; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn hex(c: [f64; 3]) -> String {
    let b = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", b(c[0]), b(c[1]), b(c[2]))
}

fn r(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

fn n(v: f64) -> String {
    let v = (v * 10.0).round() / 10.0;
    if v == v.trunc() {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

struct DrawComp {
    id: String,
    label: String,
    color: [f32; 3],
    parent: Option<usize>,
    is_soma: bool,
    pos: Option<[f64; 2]>,
    key: Option<String>,
}

struct DrawInput {
    id: String,
    label: String,
    color: [f32; 3],
    target: usize,
    y_frac: Option<f64>,
    key: Option<String>,
}

#[derive(Clone, Copy)]
struct Body {
    x: f64,
    y: f64,
    soma: bool,
}

impl Body {
    fn top(self) -> f64 {
        self.y - if self.soma { SOMA_R } else { SEG_H / 2.0 }
    }
    fn bottom(self) -> f64 {
        self.y + if self.soma { SOMA_R } else { SEG_H / 2.0 }
    }
    fn half_w(self) -> f64 {
        if self.soma { SOMA_R } else { SEG_W / 2.0 }
    }
    fn shape(self, id: &str, pad: f64, attrs: &str) -> String {
        if self.soma {
            format!(
                r#"<circle id="{id}" cx="{}" cy="{}" r="{}" {attrs}/>"#,
                n(self.x),
                n(self.y),
                n(SOMA_R + pad)
            )
        } else {
            let (w, h) = (SEG_W + 2.0 * pad, SEG_H + 2.0 * pad);
            format!(
                r#"<rect id="{id}" x="{}" y="{}" width="{}" height="{}" rx="{}" {attrs}/>"#,
                n(self.x - w / 2.0),
                n(self.y - h / 2.0),
                n(w),
                n(h),
                n(w / 2.0)
            )
        }
    }
}

#[derive(Default)]
struct Key {
    idle: Map<String, Value>,
    active: Map<String, Value>,
}

/// Draw a neuron from either `dpc/morphology@1` or legacy `dpc/network@1`.
pub fn neuron(value: &Value) -> Result<Neuron, String> {
    if value.get("compartments").is_some() {
        let m = check_morphology(value)?;
        return neuron_from_morphology(&m);
    }
    neuron_from_legacy(value)
}

/// Draw a neuron from `Morphology` (`dpc/morphology@1`).
pub fn neuron_from_morphology(m: &Morphology) -> Result<Neuron, String> {
    let idx: HashMap<&str, usize> = m
        .compartments
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.as_str(), i))
        .collect();
    let comps: Vec<DrawComp> = m
        .compartments
        .iter()
        .map(|c| DrawComp {
            id: c.id.clone(),
            label: c.label.clone(),
            color: c.color,
            parent: c.parent.as_deref().and_then(|p| idx.get(p).copied()),
            is_soma: c.is_soma,
            pos: c.pos.map(|[x, y]| [f64::from(x), f64::from(y)]),
            key: Some(c.id.clone()),
        })
        .collect();
    let inputs: Vec<DrawInput> = m
        .inputs
        .iter()
        .filter_map(|inp| {
            let &target = idx.get(inp.target.as_str())?;
            Some(DrawInput {
                id: inp.id.clone(),
                label: inp.label.clone(),
                color: inp.color,
                target,
                y_frac: inp.y_frac.map(f64::from),
                key: Some(inp.id.clone()),
            })
        })
        .collect();
    let title = if m.name.is_empty() { "Neuron" } else { &m.name };
    draw_neuron(title, &comps, &inputs)
}

fn neuron_from_legacy(network: &Value) -> Result<Neuron, String> {
    let cfg: Config = serde_json::from_value(network.clone()).map_err(|e| e.to_string())?;
    let net = &cfg.network;
    let count = net.nodes.len();
    if count == 0 {
        return Err("the network has no compartments".into());
    }
    for (i, node) in net.nodes.iter().enumerate() {
        if node.parent.is_some_and(|p| p >= count || p == i) {
            return Err(format!(
                "compartment {i} (`{}`): its parent is not another compartment",
                node.label
            ));
        }
    }
    let key_of = |lane: usize| cfg.lane_keys.get(lane).filter(|k| !k.is_empty()).cloned();
    let comps: Vec<DrawComp> = net
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| DrawComp {
            id: key_of(n.lane).unwrap_or_else(|| format!("n{i}")),
            label: n.label.clone(),
            color: n.color,
            parent: n.parent,
            is_soma: n.is_soma,
            pos: None,
            key: key_of(n.lane),
        })
        .collect();
    let inputs: Vec<DrawInput> = net
        .synapses
        .iter()
        .enumerate()
        .filter_map(|(k, s)| match s.source {
            SynSource::Input(inp) if inp < net.inputs.len() && s.target < count => {
                let input = &net.inputs[inp];
                Some(DrawInput {
                    id: key_of(input.lane).unwrap_or_else(|| format!("s{k}")),
                    label: input.label.clone(),
                    color: input.color,
                    target: s.target,
                    y_frac: None,
                    key: key_of(input.lane),
                })
            }
            _ => None,
        })
        .collect();
    let title = if net.name.is_empty() { "Neuron" } else { &net.name };
    draw_neuron(title, &comps, &inputs)
}

fn draw_neuron(title: &str, comps: &[DrawComp], inputs: &[DrawInput]) -> Result<Neuron, String> {
    let count = comps.len();
    if count == 0 {
        return Err("the network has no compartments".into());
    }
    let children: Vec<Vec<usize>> = (0..count)
        .map(|p| (0..count).filter(|&c| comps[c].parent == Some(p)).collect())
        .collect();
    let mut depth = vec![usize::MAX; count];
    let mut roots: Vec<usize> = (0..count).filter(|&i| comps[i].parent.is_none()).collect();
    if roots.is_empty() {
        roots.push(0);
    }
    let mut order = Vec::new();
    let mut stack: Vec<(usize, usize)> = roots.iter().rev().map(|&r| (r, 0)).collect();
    while let Some((i, d)) = stack.pop() {
        if depth[i] != usize::MAX {
            continue;
        }
        depth[i] = d;
        order.push(i);
        for &c in children[i].iter().rev() {
            stack.push((c, d + 1));
        }
    }
    for (i, d) in depth.iter_mut().enumerate() {
        if *d == usize::MAX {
            *d = 0;
            roots.push(i);
            order.push(i);
        }
    }
    let levels = depth.iter().max().copied().unwrap_or(0) + 1;
    let mut x = vec![0.0; count];
    let mut next = 0.0;
    fn place(i: usize, children: &[Vec<usize>], depth: &[usize], x: &mut [f64], next: &mut f64) {
        let kids: Vec<usize> = children[i]
            .iter()
            .copied()
            .filter(|&c| depth[c] == depth[i] + 1)
            .collect();
        if kids.is_empty() {
            x[i] = *next;
            *next += 1.0;
        } else {
            for &c in &kids {
                place(c, children, depth, x, next);
            }
            x[i] = (x[kids[0]] + x[kids[kids.len() - 1]]) / 2.0;
        }
    }
    for &r in &roots {
        place(r, &children, &depth, &mut x, &mut next);
    }
    let cols = next.max(1.0);
    let bodies: Vec<Body> = (0..count)
        .map(|i| {
            let auto_x = LEFT + 40.0 + (x[i] + 0.5) * COL;
            let auto_y = TOP + SEG_H / 2.0 + (levels - 1 - depth[i]) as f64 * ROW;
            let [bx, by] = comps[i].pos.unwrap_or([auto_x, auto_y]);
            Body {
                x: bx.max(LEFT + 28.0),
                y: by.max(TOP + 24.0),
                soma: comps[i].is_soma || comps[i].parent.is_none(),
            }
        })
        .collect();

    let max_body_x = bodies
        .iter()
        .map(|b| b.x + b.half_w())
        .fold(LEFT + 40.0 + cols * COL, f64::max);
    let centre = LEFT + 40.0 + cols * COL / 2.0;
    let has_input = |t: usize| inputs.iter().any(|inp| inp.target == t);
    let right_inputs = (0..count).any(|t| bodies[t].x > centre + 1.0 && has_input(t));
    let width = (max_body_x + if right_inputs { 110.0 } else { 70.0 })
        .max(LEFT + 40.0 + cols * COL + if right_inputs { 110.0 } else { 70.0 });
    let right = width - LEFT;
    let bottom = bodies.iter().map(|b| b.bottom()).fold(0.0, f64::max);
    let height = bottom + 64.0;

    let mut keys: std::collections::BTreeMap<String, Key> = Default::default();
    let mut base = Map::new();
    let mut set = |key: &Option<String>,
                   prop: String,
                   idle: Value,
                   active: Value,
                   base: &mut Map<String, Value>| {
        base.insert(prop.clone(), idle.clone());
        if let Some(k) = key {
            let e = keys.entry(k.clone()).or_default();
            e.idle.insert(prop.clone(), idle);
            e.active.insert(prop, active);
        }
    };

    let mut glows = String::new();
    let mut necks = String::new();
    let mut gates = String::new();
    let mut shapes = String::new();
    let mut labels = String::new();
    let mut wires = String::new();
    let mut dots = String::new();
    let mut syn_labels = String::new();
    let mut axon = String::new();

    for &i in &order {
        let comp = &comps[i];
        let b = bodies[i];
        let key = &comp.key;
        let color = comp.color.map(f64::from);
        let id = |part: &str| format!("n{i}-{part}");
        let comp_attr = format!(r#"data-comp="{}""#, esc(&comp.id));

        let _ = write!(
            glows,
            "{}",
            b.shape(
                &id("glow"),
                2.0,
                &format!(r#"fill="{}" opacity="0""#, hex(color))
            )
        );
        set(
            key,
            format!("{}.opacity", id("glow")),
            json!(0.0),
            json!(if b.soma { 0.9 } else { 0.72 }),
            &mut base,
        );
        let _ = write!(
            shapes,
            "{}",
            b.shape(
                &id("body"),
                0.0,
                &format!(r#"fill="{}" stroke="{}" {comp_attr}"#, hex(IDLE_FILL), hex(INK))
            )
        );
        set(
            key,
            format!("{}.fill", id("body")),
            rgba(IDLE_FILL),
            rgba(color),
            &mut base,
        );
        set(
            key,
            format!("{}.stroke", id("body")),
            rgba(INK),
            rgba(scale(color, 0.45)),
            &mut base,
        );
        let ly = b.y + 4.0;
        let _ = write!(
            labels,
            r#"<text id="{}" x="{}" y="{}" fill="{}" {comp_attr}>{}</text>"#,
            id("label"),
            n(b.x),
            n(ly),
            hex(INK),
            esc(&short(&comp.label, if b.soma { 8 } else { 6 }))
        );
        set(
            key,
            format!("{}.fill", id("label")),
            rgba(INK),
            rgba(WHITE),
            &mut base,
        );
        if let Some(p) = comp.parent {
            let pb = bodies[p];
            let sib = &children[p];
            let j = sib.iter().position(|&c| c == i).unwrap_or(0) as f64;
            let ex = pb.x + (j - (sib.len() as f64 - 1.0) / 2.0) * 18.0;
            let (yb, yt) = (b.bottom() - 2.0, pb.top() + 2.0 + (ex - pb.x).abs() * 0.35);
            let ym = (yb + yt) / 2.0;
            let _ = write!(
                necks,
                r#"<path id="{}" d="M {},{} C {},{} {},{} {},{} L {},{} C {},{} {},{} {},{} Z" fill="{}" stroke="{}" stroke-width="1.6" stroke-linejoin="round"/>"#,
                id("neck"),
                n(b.x - 8.0),
                n(yb),
                n(b.x - 4.0),
                n(ym),
                n(ex - 4.0),
                n(ym),
                n(ex - 7.0),
                n(yt),
                n(ex + 7.0),
                n(yt),
                n(ex + 4.0),
                n(ym),
                n(b.x + 4.0),
                n(ym),
                n(b.x + 8.0),
                n(yb),
                hex(NECK),
                hex(INK)
            );
            set(
                key,
                format!("{}.fill", id("neck")),
                rgba(NECK),
                rgba(color),
                &mut base,
            );
            let _ = write!(
                gates,
                "{}",
                pb.shape(
                    &id("gate"),
                    4.5,
                    &format!(
                        r#"fill="none" stroke="{}" stroke-width="2.2" stroke-dasharray="4 3" opacity="0""#,
                        hex(color)
                    )
                )
            );
            set(
                key,
                format!("{}.opacity", id("gate")),
                json!(0.0),
                json!(0.9),
                &mut base,
            );
            let _ = write!(
                labels,
                r#"<text id="{}" x="{}" y="{}" class="dpc-tag" opacity="0">gated ↓</text>"#,
                id("gated"),
                n((b.x + pb.x) / 2.0 + 14.0),
                n(ym + 3.0)
            );
            set(
                key,
                format!("{}.opacity", id("gated")),
                json!(0.0),
                json!(1.0),
                &mut base,
            );
        }
        if b.soma && axon.is_empty() {
            let (x0, y0) = (b.x, b.bottom());
            let _ = write!(
                axon,
                r#"<path id="axon-path" d="M {},{} C {},{} {},{} {},{}" fill="none" stroke="{}" stroke-width="3" stroke-linecap="round"/><polygon id="axon-tip" points="{},{} {},{} {},{}" fill="{}"/><text x="{}" y="{}" class="dpc-axon">axon</text>"#,
                n(x0),
                n(y0),
                n(x0),
                n(y0 + 22.0),
                n(x0 + 14.0),
                n(y0 + 38.0),
                n(x0 + 50.0),
                n(y0 + 44.0),
                hex(AXON),
                n(x0 + 58.0),
                n(y0 + 45.0),
                n(x0 + 46.0),
                n(y0 + 39.0),
                n(x0 + 48.0),
                n(y0 + 49.0),
                hex(AXON),
                n(x0 + 28.0),
                n(y0 + 32.0)
            );
            set(
                key,
                "axon-path.stroke".into(),
                rgba(AXON),
                rgba(color),
                &mut base,
            );
            set(
                key,
                "axon-path.stroke-width".into(),
                json!(3.0),
                json!(4.8),
                &mut base,
            );
            set(
                key,
                "axon-tip.fill".into(),
                rgba(AXON),
                rgba(color),
                &mut base,
            );
        }
    }

    let mut syns: Vec<(usize, f64, f64, bool)> = Vec::new();
    for (t, &b) in bodies.iter().enumerate() {
        let on: Vec<usize> = inputs
            .iter()
            .enumerate()
            .filter_map(|(k, inp)| (inp.target == t).then_some(k))
            .collect();
        let from_right = b.x > centre + 1.0;
        let side = if from_right { 1.0 } else { -1.0 };
        let span = if b.soma { SOMA_R * 1.2 } else { SEG_H - 28.0 };
        for (j, &k) in on.iter().enumerate() {
            let default_f = if on.len() == 1 {
                0.5
            } else {
                j as f64 / (on.len() - 1) as f64
            };
            let f = inputs[k].y_frac.unwrap_or(default_f).clamp(0.0, 1.0);
            let dy = (f - 0.5) * span;
            let dx = if b.soma {
                (SOMA_R * SOMA_R - dy * dy).max(0.0).sqrt()
            } else {
                b.half_w()
            };
            syns.push((k, b.x + side * (dx + 3.0), b.y + dy, from_right));
        }
    }
    syns.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut last = [f64::NEG_INFINITY; 2];
    for &(k, dx, dy, from_right) in &syns {
        let input = &inputs[k];
        let key = &input.key;
        let color = input.color.map(f64::from);
        let col = usize::from(from_right);
        let y = dy.max(last[col] + 18.0);
        last[col] = y;
        let id = |part: &str| format!("s{k}-{part}");
        let inp_attr = format!(r#"data-input="{}""#, esc(&input.id));
        let lx = if from_right { right } else { LEFT };
        let mx = (lx + dx) / 2.0;
        let _ = write!(
            wires,
            r#"<path id="{}" d="M {},{} C {},{} {},{} {},{}" stroke="{}" stroke-width="2" {inp_attr}/>"#,
            id("wire"),
            n(lx),
            n(y),
            n(mx),
            n(y),
            n(mx),
            n(dy),
            n(dx),
            n(dy),
            hex(WIRE)
        );
        set(
            key,
            format!("{}.stroke", id("wire")),
            rgba(WIRE),
            rgba(color),
            &mut base,
        );
        set(
            key,
            format!("{}.stroke-width", id("wire")),
            json!(2.0),
            json!(3.8),
            &mut base,
        );
        let _ = write!(
            dots,
            r#"<circle id="{}" cx="{}" cy="{}" r="3.8" fill="{}" {inp_attr}/>"#,
            id("dot"),
            n(dx),
            n(dy),
            hex(WIRE)
        );
        set(
            key,
            format!("{}.fill", id("dot")),
            rgba(WIRE),
            rgba(color),
            &mut base,
        );
        set(
            key,
            format!("{}.r", id("dot")),
            json!(3.8),
            json!(6.0),
            &mut base,
        );
        let _ = write!(
            syn_labels,
            r#"<text id="{}" x="{}" y="{}" fill="{}"{} {inp_attr}>{}</text>"#,
            id("label"),
            n(if from_right { right + 6.0 } else { LEFT - 6.0 }),
            n(y + 4.0),
            hex(MUTED),
            if from_right { r#" class="r""# } else { "" },
            esc(&short(&input.label, 5))
        );
        set(
            key,
            format!("{}.fill", id("label")),
            rgba(MUTED),
            rgba(scale(color, 0.83)),
            &mut base,
        );
    }

    let svg = format!(
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img" aria-label="{title}">"#,
            "<style>",
            ".dpc-n text{{font-family:system-ui,-apple-system,sans-serif;font-size:10.5px;font-weight:700;text-anchor:middle}}",
            ".dpc-s text{{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:11.5px;font-weight:600;text-anchor:end}}.dpc-s text.r{{text-anchor:start}}",
            ".dpc-tag{{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:9px;font-weight:400;fill:#64748b;text-anchor:start}}",
            ".dpc-axon{{font-family:system-ui,-apple-system,sans-serif;font-size:9.5px;font-style:italic;fill:#64748b}}",
            "</style>",
            r#"<defs><filter id="dpc-glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="5.5"/></filter></defs>"#,
            r##"<rect width="{w}" height="{h}" fill="#ffffff"/>"##,
            r#"<g filter="url(#dpc-glow)">{glows}</g>{axon}"#,
            r#"<g fill="none" stroke-linecap="round">{wires}</g>"#,
            r##"<g stroke="#ffffff" stroke-width="1">{dots}</g>"##,
            r#"<g class="dpc-s">{syn_labels}</g>"#,
            "{necks}{gates}",
            r#"<g stroke-width="1.8">{shapes}</g>"#,
            r#"<g class="dpc-n">{labels}</g>"#,
            "</svg>"
        ),
        w = n(width),
        h = n(height),
        title = esc(title),
        glows = glows,
        axon = axon,
        wires = wires,
        dots = dots,
        syn_labels = syn_labels,
        necks = necks,
        gates = gates,
        shapes = shapes,
        labels = labels,
    );
    let keys: Map<String, Value> = keys
        .into_iter()
        .map(|(k, v)| {
            (
                k,
                json!([
                    { "name": "idle", "coord": 0.0, "values": v.idle },
                    { "name": "active", "coord": 1.0, "values": v.active },
                ]),
            )
        })
        .collect();
    Ok(Neuron {
        svg,
        keyframes: json!({ "base": base, "keys": keys }),
    })
}

fn short(s: &str, max: usize) -> String {
    if s.chars().count() > max {
        let mut t: String = s.chars().take(max - 1).collect();
        t.push('…');
        t
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::morphology::example_morphology;

    #[test]
    fn morphology_draws_with_data_attrs_and_keys() {
        let m = example_morphology();
        let d = neuron(&m).unwrap();
        assert!(d.svg.starts_with("<svg") && d.svg.ends_with("</svg>"));
        assert!(d.svg.contains(r#"data-comp="seg_a""#));
        assert!(d.svg.contains(r#"data-comp="soma""#));
        assert!(d.svg.contains(r#"data-input="syn_a1""#));
        for k in ["syn_a1", "syn_a2", "seg_a", "syn_b1", "syn_b2", "soma"] {
            assert!(d.keyframes["keys"].get(k).is_some(), "missing key {k}");
        }
        for prop in d.keyframes["base"].as_object().unwrap().keys() {
            let id = prop.split('.').next().unwrap();
            assert!(d.svg.contains(&format!(r#"id="{id}""#)), "{id} not drawn");
        }
    }

    #[test]
    fn a_bad_tree_is_refused() {
        let mut m = example_morphology();
        m["compartments"][0]["parent"] = json!("missing");
        assert!(neuron(&m).unwrap_err().contains("parent"));
        assert!(neuron(&json!({ "compartments": [], "inputs": [] })).is_err());
    }
}
