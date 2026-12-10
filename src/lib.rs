//! This project's module: the trace player (gizmos' `gizmo-player`) playing a dendritic-plateau
//! network (`gizmo_dpc::package::DpcNetwork`): the neuron drawn from the network, its simulation
//! as the trace, simulated again in the page when a reader drags input spikes. `gizmo bundle`
//! builds it for the published instances, and `src/bin/gizmo.rs` is the project's own `gizmo`.

use gizmo_dpc::package::DpcNetwork;

/// This project's packages: the trace player, with a network to generate from (and, where
/// instances are made, the figures as examples; a page's module leaves them out).
pub fn packages() -> gizmo_package::Packages {
    let network = if cfg!(target_arch = "wasm32") {
        DpcNetwork::drawing_and_trace()
    } else {
        DpcNetwork::drawing_and_trace().with_examples()
    };
    let mut ps = gizmo_package::Packages::new();
    ps.add(gizmo_player::package::trace_player().component(network));
    ps
}

gizmo_package::export!(crate::packages);
