//! The explorer project's module: the `dpc` package (WebGPU), from crates/gizmo-dpc.

/// This project's packages.
pub fn packages() -> gizmo_package::Packages {
    let mut ps = gizmo_package::Packages::new();
    ps.add(gizmo_dpc::package::explorer_package());
    ps
}

gizmo_package::export!(crate::packages);
