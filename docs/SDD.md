# Software Design Document (SDD): IQ CITY FACILITY OFFICE

## 1. Purpose and Scope
A single-page, mobile-first landing page for **IQ CITY FACILITY OFFICE**, located at Sovapur, Bijra, Road, P.O, Jemua, Durgapur, West Bengal 713205.

## 2. Data Sources
| Data | Source |
|---|---|
| Name, category (Non-profit organization), address, plus code (H89M+PR), hours (9 AM - 6 PM), rating (3.3), photo | Google Maps listing |
| Resident service directory & helpdesk desks | **Sample content**, because the listing has no service directory. To be replaced with confirmed office details. |

## 3. Architecture
```
web/ (HTML+CSS+JS) --imports--> web/pkg (wasm-bindgen) --calls--> facility-wasm --uses--> facility-core
```
- **facility-core**: pure Rust, zero dependencies. Holds listing constants, `SERVICES`, `by_category`, `checklist_count`, `services_json`, and 6 unit tests.
- **facility-wasm**: thin `#[wasm_bindgen]` wrappers (`services_json`, `checklist_count`, `address`, `hours`).
- **web/**: static page. `app.js` loads the WASM module and falls back to an embedded JS array if WASM is not built locally.
- **CI** (`ci.yml`): `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `wasm32-unknown-unknown` check. **Deploy** (`pages.yml`): `wasm-pack` build, then publish `web/` to `gh-pages`.

## 4. UI Design
Sections: hero (complex aerial photo, rating, CTA), resident services (category tabs, add-to-checklist, selected count), about, visit (address, hours, plus code, Google Maps button), and project docs.

## 5. Quality Attributes
Mobile-friendly (viewport meta, fluid type, responsive layout). Accessible (alt text, tab roles). Zero third-party runtime dependencies.
