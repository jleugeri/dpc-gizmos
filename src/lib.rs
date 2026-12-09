//! The `dpc-svg` gizmo package (crates/gizmo-dpc) as this project's module: `gizmo bundle` builds
//! it for the published instances, and `src/bin/gizmo.rs` is the project's own `gizmo`.

/// This project's packages.
pub fn packages() -> gizmo_package::Packages {
    let mut ps = gizmo_package::Packages::new();
    ps.add(gizmo_dpc::package::svg_package());
    ps
}

gizmo_package::export!(crate::packages);
