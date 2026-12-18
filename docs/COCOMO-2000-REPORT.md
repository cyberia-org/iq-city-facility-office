# COCOMO II (2000) Report: IQ CITY FACILITY OFFICE

**Model:** COCOMO II.2000 Post-Architecture, nominal scale factors. Reference: [Google Maps listing](https://maps.app.goo.gl/sc163y6LTSd5BfLf7?g_st=ac).

## 1. Size (non-blank lines, measured)
| Module | Language | SLOC |
|---|---|---:|
| `crates/facility-core` (6 unit tests) | Rust | 158 |
| `crates/facility-wasm` | Rust | 17 |
| `web/` (`index.html`, `styles.css`, `app.js`) | HTML/CSS/JS | 164 |
| Cargo manifests and CI/CD workflows | TOML/YAML | 78 |
| **Total** | | **417 (0.417 KSLOC)** |

## 2. Scale Factors
Sum of SF = 18.97, so E = 0.91 + 0.01 x 18.97 = **1.0997**.

## 3. Effort & Schedule
- A = 2.94, C = 3.67, EAF = 0.92 (strong tooling, no runtime dependencies).
- Effort = 2.94 x 0.417^1.0997 x 0.92 = **1.03 person-months**.
- SE = 0.28 + 0.2 x (E - 0.91) = 0.3179. Schedule = 3.67 x 1.03^0.3179 = **3.71 months** (nominal).
- Average staffing = 0.28 FTE.

## 4. Summary
0.417 KSLOC, about 1.03 PM and 3.7 months nominal. Delivered in one AI-assisted sprint. COCOMO calibrates for far larger systems, so the figures are indicative only.
