//! This project's own `gizmo`: `gizmo validate`, `generate`, `new`, `dev` and `bundle` with the
//! `dpc-svg` package.

fn main() -> std::process::ExitCode {
    gizmo_cli::run_with_packages(dpc_gizmos::packages())
}
