//! The `dpc` WebGPU explorer engine: all five scenarios, draggable input lanes, live playhead.

pub use gizmo_dpc::DpcGizmo;

#[cfg(target_arch = "wasm32")]
mod wasm_entry {
    use gizmo_core::wasm::{GizmoHandle, create_gizmo_with};
    use wasm_bindgen::prelude::*;

    use crate::DpcGizmo;

    /// Gizmo types this module creates (Gizmo Studio lists them as engines).
    #[wasm_bindgen]
    pub fn gizmo_types() -> Vec<String> {
        vec!["dpc".to_string()]
    }

    /// Capabilities JSON without a GPU device.
    #[wasm_bindgen]
    pub fn gizmo_capabilities(name: String) -> Option<String> {
        (name == "dpc").then(|| DpcGizmo::capabilities().to_json())
    }

    #[wasm_bindgen]
    pub async fn create_gizmo(
        name: String,
        view_id: Option<String>,
        canvas: Option<web_sys::HtmlCanvasElement>,
    ) -> Result<GizmoHandle, JsValue> {
        match (name.as_str(), canvas) {
            ("dpc", Some(c)) => {
                let vid = view_id.unwrap_or_else(|| "main".to_string());
                create_gizmo_with(vid, c, |gpu| Ok(Box::new(DpcGizmo::new(gpu)))).await
            }
            ("dpc", None) => Err(JsValue::from_str("the dpc explorer needs a WebGPU canvas")),
            (other, _) => Err(JsValue::from_str(&format!("Unknown gizmo '{other}'"))),
        }
    }
}
