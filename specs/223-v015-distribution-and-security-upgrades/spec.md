# Spec 223: v0.15.0 Distribution & Security/Dependency Upgrades

## Goal
1. **Distribution**:
   - Publish `paperpilot-cli` to `crates.io` with `cargo binstall` metadata support.
   - Add a Windows `winget` package manifest.
2. **Security & Dependency Upgrades**:
   - Upgrade `pyo3` `0.24` → `0.29` in `paperpilot-py`.
   - Upgrade `rsa` `0.9.10` → `0.10` in `paperpilot-pdf` signing.
   - Monitor/upgrade upstream `zip 9.x` (`docx-rs`, `office_oxide`, `rust_xlsxwriter`) and `libsql` (`rustls 0.22.4` / `h2 0.3.27`) as compatible releases land.

## Constraints
- Keep `pyo3` and `rsa` upgrades in clean, isolated PRs/commits so regressions are easy to bisect.
- Build/test with `-j 4` (8 GB RAM).
- Follow Spec → TDD (Red → Green → Real E2E) → Local AI Review → Verify & Ship.
