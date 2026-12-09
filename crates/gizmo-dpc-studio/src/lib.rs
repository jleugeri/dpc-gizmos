//! Studio tab for the `dpc-svg` engine: the dendritic-plateau network editor (`ui/dpc.js`).

use gizmo_plugin::{StaticTarget, StudioTab, UiAssets};

pub const DPC: StudioTab = StudioTab {
    id: "dpc-svg",
    label: "Dendrites",
    targets: &[StaticTarget::Engine("dpc-svg")],
    ui: UiAssets {
        entry: "dpc.js",
        files: &[
            ("dpc.js", include_str!("../ui/dpc.js")),
            (
                "demo/dpc-sequence1.network.json",
                include_str!("../../../assets/dpc-sequence1.network.json"),
            ),
            (
                "demo/dpc-sequence1-neuron.svg",
                include_str!("../../../assets/dpc-sequence1-neuron.svg"),
            ),
            (
                "demo/dpc-sequence1-neuron.keyframes.json",
                include_str!("../../../assets/dpc-sequence1-neuron.keyframes.json"),
            ),
        ],
    },
};
