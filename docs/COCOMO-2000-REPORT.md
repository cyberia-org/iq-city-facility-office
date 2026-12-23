# COCOMO II.2000 & COCOMO 81 Engineering Report — `IQ CITY FACILITY OFFICE`

- **Repository:** https://github.com/cyberia-org/iq-city-facility-office
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/iq-city-facility-office/cocomo.html
- **Reference: [Google Maps listing](https://maps.app.goo.gl/sc163y6LTSd5BfLf7?g_st=ac).**************
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Rust (`crates/*`) | 4 | 217 | 22 | 5 | **190** |
| Web Frontend (`web/`) | 3 | 186 | 7 | 2 | **177** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 66 | 15 | 0 | **51** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **427** |
| **All Tracked Text Total** | **17** | — | — | — | **499** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.427$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.427 | 0.98 | 149.3 | 2.48 | 0.40 | **$11,056** | **9,39,745** |
| Basic COCOMO 81 — Semi-Detached | 0.427 | 1.16 | 175.8 | 2.63 | 0.44 | **$13,021** | **11,06,751** |
| COCOMO II.2000 — Nominal | 0.427 | 1.15 | 175.3 | 3.84 | 0.30 | **$12,983** | **11,03,515** |
| COCOMO II.2000 — Classical Calibrated | 0.427 | 0.57 | 86.6 | 3.10 | 0.18 | **$6,417** | **5,45,469** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.427 | 0.27 | 40.5 | 2.50 | 0.11 | **$3,000** | **2,54,975** |

### B. All Tracked Text ($K = 0.499$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.499 | 1.16 | 175.8 | 2.64 | 0.44 | **$13,021** | **11,06,792** |
| Basic COCOMO 81 — Semi-Detached | 0.499 | 1.38 | 209.3 | 2.80 | 0.49 | **$15,503** | **13,17,781** |
| COCOMO II.2000 — Nominal | 0.499 | 1.37 | 208.1 | 4.06 | 0.34 | **$15,409** | **13,09,778** |
| COCOMO II.2000 — Classical Calibrated | 0.499 | 0.67 | 101.7 | 3.25 | 0.21 | **$7,529** | **6,39,993** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.499 | 0.31 | 47.1 | 2.61 | 0.12 | **$3,485** | **2,96,218** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **427 SLOC** (`10` files) | **499 SLOC** (`17` files) |
| **COCOMO II.2000 — Nominal** | **1.15 PM** · 3.84 mo · **$12,983** (`11,03,515 INR`) | 1.37 PM · 4.06 mo · **$15,409** (`13,09,778 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **0.57 PM** · 3.10 mo · **$6,417** (`5,45,469 INR`) | 0.67 PM · 3.25 mo · **$7,529** (`6,39,993 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.27 PM** · 2.50 mo · **$3,000** (`2,54,975 INR`) | 0.31 PM · 2.61 mo · **$3,485** (`2,96,218 INR`) |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **6** attributed AI session(s) and enriched via `gh` for `cyberia-org/iq-city-facility-office`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/iq-city-facility-office`](https://github.com/cyberia-org/iq-city-facility-office) (Public, `109 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **6** |
| **Deduplicated Brain Data** | **4.33 MB** (`4,433.0 KB`) |
| **Raw Brain On-Disk Footprint** | 7.09 MB (`7,260.4 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **174,308** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `10.38 KB/SLOC` (`408.2 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `40.67x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$3,000** (`2,54,975 INR`, `0.27 PM`) |
| **Brain-Weighted Pro LLM Allocation (5.09% share)** | **$18** (`1,527 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 1,107.1 KB | 1.08 MB | 25.0% |
| Steps, Tasks & Messages | 2,843.2 KB | 2.78 MB | 64.1% |
| Scratch Scripts (`scratch/`) | 99.4 KB | 0.10 MB | 2.2% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 383.3 KB | 0.37 MB | 8.6% |

<!-- END_BRAIN_DATA_ADDENDUM -->
