# 🏛️ DSP Disposal Plant — Pure Rust + WebAssembly

All-screen responsive (`320px`–`2560px`) civic facility overview page for **DSP Disposal Plant** (`Government office`), built with pure Rust + WebAssembly (`wasm-bindgen`).

- **Live Site**: https://cyberia-org.github.io/dsp-disposal-plant/
- **Verified Location**: `H87P+HGC, B-Zone, Durgapur, West Bengal 713205`
- **Google Maps**: https://maps.app.goo.gl/Hc3Ektiqy1WUHQp2A
- **COCOMO II.2000 Report**: [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md) | [Web Report](https://cyberia-org.github.io/dsp-disposal-plant/cocomo.html)

## Workspace

- `crates/disposal-core` — Pure Rust listing metadata, municipal disposal overview modules, checklist logic, and viewport tier detection (`xs`, `mobile`, `tablet`, `desktop`, `ultrawide`).
- `crates/disposal-wasm` — `wasm-bindgen` exports consumed by `web/app.js`.
- `web/` — Responsive facility UI with self-hosted multi-resolution Google Maps site JPEGs (`480w`, `960w`, `1440w`).
