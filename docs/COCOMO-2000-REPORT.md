# COCOMO II.2000 & COCOMO 81 Engineering Report — DSP Disposal Plant (`cyberia-org/dsp-disposal-plant`)

- **Repository**: `https://github.com/cyberia-org/dsp-disposal-plant`
- **Live Site**: `https://cyberia-org.github.io/dsp-disposal-plant/`
- **Stack**: Pure Rust + WebAssembly (`wasm-bindgen`), Responsive HTML5/CSS3, Self-Hosted Multi-Resolution Site Photography
- **Cost Rate**: `$11,250 / Person-Month` (`85 INR = 1 USD`, `152 Hours / PM`)

## Executive Summary

| Executive Metric | Code & Configs Only (`832 SLOC`) | All Tracked Text (`863 SLOC`) |
| :--- | ---: | ---: |
| **Codebase Size** | **832 SLOC** (10 files) | **863 SLOC** (13 files) |
| **COCOMO II.2000 — Nominal** | `2.40 PM` · `4.85 mo` · **$27,018** (`22,96,563 INR`) | `2.50 PM` · `4.91 mo` · **$28,127** (`23,90,836 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | `1.13 PM` · `3.82 mo` · **$12,761** (`10,84,667 INR`) | `1.18 PM` · `3.87 mo` · **$13,285** (`11,29,192 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | `0.51 PM` · `2.96 mo` · **$5,739** (`4,87,790 INR`) | `0.53 PM` · `3.00 mo` · **$5,974** (`5,07,814 INR`) |

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | SLOC |
| :--- | ---: | ---: |
| Web Frontend (`web/index.html`, `web/styles.css`, `web/app.js`) | 3 | **533** |
| Rust (`crates/disposal-core`, `crates/disposal-wasm`) | 2 | **221** |
| Manifests & CI/CD (`Cargo.toml`, `crates/*/Cargo.toml`, `.github/workflows/*`) | 5 | **78** |
| Markdown & Metadata (`README.md`, `.gitignore`, `LICENSE`) | 3 | **31** |
| **Code, Configs & Build Subtotal** | **10** | **832** |
| **All Tracked Text Total** | **13** | **863** |

## 2. COCOMO II.2000 & COCOMO 81 Estimates — Code & Configs (`K = 0.832 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.832 | 1.98 | 300.7 | 3.24 | 0.61 | **$22,258** | **18,91,961** |
| Basic COCOMO 81 — Semi-Detached | 0.832 | 2.44 | 371.1 | 3.42 | 0.71 | **$27,467** | **23,34,699** |
| COCOMO II.2000 — Nominal | 0.832 | 2.40 | 365.0 | 4.85 | 0.50 | **$27,018** | **22,96,563** |
| COCOMO II.2000 — Classical Calibrated | 0.832 | 1.13 | 172.4 | 3.82 | 0.30 | **$12,761** | **10,84,667** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.832** | **0.51** | **77.5** | **2.96** | **0.17** | **$5,739** | **4,87,790** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates — All Tracked Text (`K = 0.863 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.863 | 2.06 | 312.5 | 3.29 | 0.63 | **$23,130** | **19,66,048** |
| Basic COCOMO 81 — Semi-Detached | 0.863 | 2.54 | 386.6 | 3.47 | 0.73 | **$28,616** | **24,32,343** |
| COCOMO II.2000 — Nominal | 0.863 | 2.50 | 380.0 | 4.91 | 0.51 | **$28,127** | **23,90,836** |
| COCOMO II.2000 — Classical Calibrated | 0.863 | 1.18 | 179.5 | 3.87 | 0.31 | **$13,285** | **11,29,192** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.863** | **0.53** | **80.7** | **3.00** | **0.18** | **$5,974** | **5,07,814** |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **2** attributed AI session(s) and enriched via `gh` for `cyberia-org/dsp-disposal-plant`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/dsp-disposal-plant`](https://github.com/cyberia-org/dsp-disposal-plant) (Public, `2,005 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **2** |
| **Deduplicated Brain Data** | **0.77 MB** (`789.5 KB`) |
| **Raw Brain On-Disk Footprint** | 0.99 MB (`1,018.0 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **15,091** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.95 KB/SLOC` (`18.1 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `0.39x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$5,699** (`4,84,442 INR`, `0.51 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.91% share)** | **$3** (`272 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 116.1 KB | 0.11 MB | 14.7% |
| Steps, Tasks & Messages | 52.4 KB | 0.05 MB | 6.6% |
| Scratch Scripts (`scratch/`) | 91.8 KB | 0.09 MB | 11.6% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 529.1 KB | 0.52 MB | 67.0% |

<!-- END_BRAIN_DATA_ADDENDUM -->
