//! The `dpc-svg` engine as a [`gizmo_plugin::Plugin`].

use gizmo_core::Gizmo;
use gizmo_plugin::{Plugin, Role};

use crate::DpcSvgGizmo;

pub struct DpcEngine;

impl Plugin for DpcEngine {
    fn id(&self) -> &str {
        "dpc"
    }
    fn label(&self) -> &str {
        "Dendritic plateau engine"
    }
    fn roles(&self) -> Vec<Role> {
        vec![Role::Engine {
            id: "dpc-svg".into(),
            label: "Dendrites".into(),
            config_version: 1,
            // Published pages use this repository's own module (`gizmo bundle`).
            runtime: None,
        }]
    }
    fn create_gizmo(&self, engine: &str) -> Option<Box<dyn Gizmo>> {
        (engine == "dpc-svg").then(|| Box::new(DpcSvgGizmo::new()) as Box<dyn Gizmo>)
    }
}
