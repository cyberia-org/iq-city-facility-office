# IQ CITY FACILITY OFFICE

Landing page for **IQ CITY FACILITY OFFICE** – Sovapur, Bijra, Road, P.O, Jemua, Durgapur, West Bengal 713205.
[Google Maps](https://maps.app.goo.gl/sc163y6LTSd5BfLf7?g_st=ac)

Stack: Rust workspace (`facility-core` logic + tests, `facility-wasm` bindings) + static `web/`, deployed to `gh-pages` by GitHub Actions.

> Name, category, address, hours, plus code, rating and photo come from the Google Maps listing. Service directory items are **sample content** – confirm with the facility office.

```bash
cargo test --workspace
wasm-pack build crates/facility-wasm --release --target web --out-dir ../../web/pkg
python3 -m http.server -d web
```

Docs: [SDD](docs/SDD.md) · [GDD](docs/GDD.md) · [SDLC](docs/SDLC.md) · [Agile Sprints](docs/AGILE-SPRINTS.md) · [COCOMO II](docs/COCOMO-2000-REPORT.md)
