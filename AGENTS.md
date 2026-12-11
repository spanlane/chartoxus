# `chartoxus` Instructions

- `#![forbid(unsafe_code)]`: Unsafe code is forbidden across the crate.
- Tailwind-free semantic hooks: Expose `data-chart-*` and `cx-*` semantic hooks; never hardcode Tailwind utility classes.
- Blitz Native & Web WASM substrate invariants:
  - Use `currentColor` for SVG theming where appropriate in Blitz.
  - Route pointer hit-testing through an HTML `PointerOverlay`.
  - Route keyboard navigation through a `KeyboardHitLayer`.
- Single guarded test harness: `autotests = false` with `[[test]] name = "all"` (`tests/all.rs`).
