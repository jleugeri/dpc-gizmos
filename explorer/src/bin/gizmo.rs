//! This project's own `gizmo`, with the `dpc` package.

fn main() -> std::process::ExitCode {
    gizmo_cli::run_with_packages(dpc_explorer::packages())
}
