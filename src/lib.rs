//! The `dpc-svg` engine as a gizmo WASM module (what `instances/*/gizmo.json` load).

pub use gizmo_dpc::DpcSvgGizmo;

#[cfg(target_arch = "wasm32")]
mod wasm_entry {
    use gizmo_core::Gizmo;
    use gizmo_core::wasm::{GizmoHandle, create_svg_gizmo_with};
    use wasm_bindgen::prelude::*;

    use crate::DpcSvgGizmo;

    /// Gizmo types this module creates (Gizmo Studio lists them as engines).
    #[wasm_bindgen]
    pub fn gizmo_types() -> Vec<String> {
        vec!["dpc-svg".to_string()]
    }

    /// Capabilities JSON without mounting (views, params, actions, readouts).
    #[wasm_bindgen]
    pub fn gizmo_capabilities(name: String) -> Option<String> {
        (name == "dpc-svg")
            .then(|| DpcSvgGizmo::new().capabilities_json())
            .flatten()
    }

    #[wasm_bindgen]
    pub async fn create_gizmo(
        name: String,
        _view_id: Option<String>,
        _canvas: Option<web_sys::HtmlCanvasElement>,
    ) -> Result<GizmoHandle, JsValue> {
        match name.as_str() {
            "dpc-svg" => create_svg_gizmo_with(|| Ok(Box::new(DpcSvgGizmo::new()))),
            other => Err(JsValue::from_str(&format!("Unknown gizmo '{other}'"))),
        }
    }
}
