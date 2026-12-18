# SDLC: IQ CITY FACILITY OFFICE

Model: Iterative Agile delivery within structured engineering phases.

| Phase | Activities | Output |
|---|---|---|
| Requirements | Extract Maps listing details, define Rust + WASM + GitHub Pages scope | [SDD](SDD.md) |
| Design | Core/WASM/web split, data sources, residential emerald UI | [SDD](SDD.md), [GDD](GDD.md) |
| Implementation | `facility-core` with TDD, `facility-wasm` bindings, static `web/` | `crates/`, `web/` |
| Testing | `cargo fmt`, `cargo clippy`, `cargo test`, `wasm32` check, headless Chromium verification | CI results |
| Deployment | GitHub Actions `wasm-pack` build + publish to `gh-pages` | Live site |
| Maintenance | Replace sample service directory, confirm weekday hours/phone from office | [Agile Sprints](AGILE-SPRINTS.md) |
