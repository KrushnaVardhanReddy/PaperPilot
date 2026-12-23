.PHONY: all build build-release build-cli run run-release dist check review-check test test-backend test-frontend test-e2e test-e2e-all-90 test-e2e-suite-1 test-e2e-suite-2 test-e2e-suite-3 gen-corpus-suite-1 gen-corpus-suite-2 gen-corpus-suite-3 gen-corpus test-all test-wasm build-wasm check-wasm lint format clean clean-sweep clean-cache clean-all-cache dev dev-ui test-tri-e2e preview-docs build-docs run-docs build-linux build-windows build-macos dist-linux dist-windows dist-macos docker-build docker-up docker-down docker-logs docker-shell build-android build-android-release run-android install-android install-android-release log-android test-wave1 test-wave2 test-wave3 test-wave4 test-wave5 test-wave6 test-wave7 test-wave8 test-waves test-waves-all test-e2e-real-90 test-e2e-real-s1 test-e2e-real-s2 test-e2e-real-s3 test-desktop-e2e test-desktop-e2e-batch1 test-desktop-e2e-batch2 test-desktop-e2e-batch3 test-desktop-e2e-batch4 test-desktop-e2e-batch5 test-desktop-e2e-batch6 test-desktop-e2e-batch7 test-desktop-e2e-batch8 test-desktop-e2e-batch9 test-desktop-e2e-batch10

# Auto-detect Windows and configure Git Bash / tools in PATH for GNU Make
ifeq ($(OS),Windows_NT)
  ifneq ($(wildcard C:/Program\ Files/Git/usr/bin/sh.exe),)
    export PATH := C:/Program Files/Git/usr/bin;C:/Program Files/Git/bin;$(PATH)
  else ifneq ($(wildcard $(LOCALAPPDATA)/Programs/Git/bin/sh.exe),)
    export PATH := $(LOCALAPPDATA)/Programs/Git/usr/bin;$(LOCALAPPDATA)/Programs/Git/bin;$(PATH)
  endif
else
  # Ensure Node.js and local node_modules binaries are found on Linux/macOS
  export PATH := $(HOME)/.nvm/versions/node/v26.12.1/bin:$(HOME)/.cargo/bin:$(PATH)
endif

# Cap Cargo parallel jobs globally so local builds/tests don't OOM or crash the IDE
export CARGO_BUILD_JOBS ?= 4

# Default target
all: format lint test-all build

# Build the Rust workspace (debug)
build:
	cargo build --workspace

# Build the paperpilot CLI binary (required for unmocked CLI tests)
build-cli:
	cargo build --bin paperpilot -j 4

# Build and run the standalone desktop application
run: build-release
ifeq ($(OS),Windows_NT)
	./target/release/desktop.exe
else
	./target/release/desktop
endif

# Install desktop dependencies
install-desktop:
	@node -e "const fs = require('fs'); const missing = !fs.existsSync('apps/desktop/node_modules') || (!fs.existsSync('apps/desktop/node_modules/.bin/tauri') && !fs.existsSync('apps/desktop/node_modules/.bin/tauri.cmd')) || !fs.existsSync('apps/desktop/node_modules/xlsx'); if (missing) { console.log('Installing desktop dependencies...'); require('child_process').execSync('npm install', { cwd: 'apps/desktop', stdio: 'inherit' }); }"

# Run desktop in live-reload dev mode (starts Vite + debug Tauri)
dev: install-desktop
ifeq ($(OS),Windows_NT)
	@powershell -NoProfile -Command "Get-NetTCPConnection -LocalPort 1420 -ErrorAction SilentlyContinue | ForEach-Object { Stop-Process -Id $$_.OwningProcess -Force -ErrorAction SilentlyContinue }" 2>/dev/null || true
else
	@fuser -k 1420/tcp 2>/dev/null || true
endif
	cd apps/desktop && (npx tauri dev || npm run tauri dev)

# Run desktop UI in pure browser Vite dev mode (without Tauri native wrapper)
dev-ui:
	cd apps/desktop && pnpm run dev

# Run web portal in live-reload dev mode
run-web:
	cd apps/web && npm run dev

# Run embed widget dev server
run-embed:
	cd apps/embed && npm run dev

# Run Cloudflare edge worker locally
run-edge:
	cd apps/edge && npm run dev

# Run documentation portal in live-reload dev mode
run-docs:
	cd apps/docs && npm run dev

# Run both web portal (5173) and docs portal (4321) concurrently
run-all-web:
	npx concurrently -n "web,docs" -c "blue,green" "cd apps/web && npm run dev" "cd apps/docs && npm run dev"

# Build documentation portal static bundle (with search index)
build-docs:
	cd apps/docs && npm run build

# Preview documentation portal production build with working Pagefind search
preview-docs: build-docs
	cd apps/docs && npm run preview

# Build the production standalone desktop app (release) with embedded frontend
build-release:
	cd apps/desktop && npx tauri build --no-bundle
	@echo "\n=== Release Binary Size ==="
	@ls -lh target/release/desktop

# Cross-compilation & Multi-Platform builds
# Linux (native or target)
build-linux:
	cargo build --workspace --release --target x86_64-unknown-linux-gnu

# Windows cross-compilation
build-windows:
	cargo build --workspace --release --target x86_64-pc-windows-gnu

# macOS cross-check / notice (macOS binaries require Darwin host/SDK or GitHub Actions runner)
build-macos:
	@echo "Notice: Compiling Tauri / macOS binaries locally requires macOS (Darwin) or a cross-toolchain."
	@echo "Trigger GitHub Actions Rust CI or use: gh workflow run rust.yml for macOS build."

# Android builds & installation
# Note: uses CARGO_BUILD_JOBS=2 and --no-default-features for lean, responsive mobile compilation
# Auto-detect Android SDK if not already set by user environment
ifeq ($(ANDROID_HOME),)
  ifneq ($(wildcard $(HOME)/Android/Sdk),)
    export ANDROID_HOME := $(HOME)/Android/Sdk
  else ifneq ($(wildcard $(HOME)/AndroidSDK),)
    export ANDROID_HOME := $(HOME)/AndroidSDK
  else ifneq ($(wildcard /usr/lib/android-sdk),)
    export ANDROID_HOME := /usr/lib/android-sdk
  endif
endif

# Auto-detect NDK from ANDROID_HOME if not already set
ifeq ($(NDK_HOME),)
  ifneq ($(wildcard $(ANDROID_HOME)/ndk),)
    export NDK_HOME := $(lastword $(sort $(wildcard $(ANDROID_HOME)/ndk/*)))
  else ifneq ($(ANDROID_NDK_HOME),)
    export NDK_HOME := $(ANDROID_NDK_HOME)
  endif
endif

ifneq ($(ANDROID_HOME),)
  export PATH := $(ANDROID_HOME)/cmdline-tools/latest/bin:$(ANDROID_HOME)/platform-tools:$(PATH)
endif

build-android:
	cd apps/desktop && CARGO_BUILD_JOBS=$${CARGO_BUILD_JOBS:-2} npx tauri android build --debug --target aarch64 --apk -- --no-default-features

build-android-release:
	cd apps/desktop && CARGO_BUILD_JOBS=$${CARGO_BUILD_JOBS:-2} npx tauri android build --target aarch64 --apk -- --no-default-features

run-android:
	cd apps/desktop && CARGO_BUILD_JOBS=$${CARGO_BUILD_JOBS:-2} npx tauri android dev

install-android: build-android
	adb install -r apps/desktop/src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk 2>/dev/null || \
	adb install -r apps/desktop/src-tauri/gen/android/app/build/outputs/apk/arm64-v8a/debug/app-arm64-v8a-debug.apk 2>/dev/null || \
	find apps/desktop/src-tauri/gen/android/app/build/outputs/apk -name "*.apk" -exec adb install -r {} +

install-android-release: build-android-release
	adb install -r apps/desktop/src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release-signed.apk 2>/dev/null || \
	adb install -r apps/desktop/src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release-unsigned.apk 2>/dev/null || \
	find apps/desktop/src-tauri/gen/android/app/build/outputs/apk -name "*release*.apk" -exec adb install -r {} +

log-android:
	adb logcat -v color | grep -iE "paperpilot|tauri|chromium"

# Package standalone desktop installers (AppImage, deb)
dist:
	cd apps/desktop && npm run tauri build
	@echo "\n=== Built Package Bundles ==="
	@find target/release/bundle -type f -exec ls -lh {} + 2>/dev/null || true

# Distribution packaging per target platform
dist-linux:
	cd apps/desktop && npx tauri build --bundles appimage,deb

dist-windows:
	cd apps/desktop && npx tauri build --target x86_64-pc-windows-msvc --bundles nsis,msi

dist-macos:
	@echo "Notice: Packaging macOS DMGs/bundles requires a macOS runner (see .github/workflows/rust.yml)."


# Check for Rust compilation errors and Svelte errors
check:
	cargo check --workspace
	cd apps/desktop && npm run check

# Run all backend unit and integration tests
test-backend:
	cargo test --workspace

# Run frontend unit/component tests (if any, otherwise just check)
test-frontend:
	cd apps/desktop && npm run check

# Run the end-to-end Playwright tests for the frontend/Tauri app
test-e2e:
	cd apps/desktop && npx playwright test

# Run all 90 tools zero-mock deep semantic E2E test suites (Suites 1, 2, and 3)
test-e2e-all-90: build-cli test-e2e-suite-1 test-e2e-suite-2 test-e2e-suite-3

# Generate high-fidelity test corpus for Suite 1
gen-corpus-suite-1: build-cli
	@bash scripts/gen_corpus_suite1.sh

# Generate high-fidelity test corpus for Suite 2
gen-corpus-suite-2: build-cli
	@bash scripts/gen_corpus_suite2.sh

# Generate high-fidelity test corpus for Suite 3
gen-corpus-suite-3: build-cli
	@bash scripts/gen_corpus_suite3.sh

# Generate complete enterprise test corpus (Suites 1, 2, and 3)
gen-corpus: build-cli gen-corpus-suite-1 gen-corpus-suite-2 gen-corpus-suite-3
	@echo "Enterprise test corpus generated successfully."

# Run Suite 1: Tools 01-30 (Page Operations & Imposition)
test-e2e-suite-1: build-cli
	cd apps/desktop && env -u HTTP_PROXY -u HTTPS_PROXY -u http_proxy -u https_proxy NO_PROXY=localhost,127.0.0.1 no_proxy=localhost,127.0.0.1 ./node_modules/.bin/playwright test tests/e2e_suite_1_page_operations.spec.ts $(ARGS)

# Run Suite 2: Tools 31-60 (Security, Cryptography & Forms)
test-e2e-suite-2: build-cli
	cd apps/desktop && env -u HTTP_PROXY -u HTTPS_PROXY -u http_proxy -u https_proxy NO_PROXY=localhost,127.0.0.1 no_proxy=localhost,127.0.0.1 ./node_modules/.bin/playwright test tests/e2e_suite_2_security_forms.spec.ts $(ARGS)

# Run Suite 3: Tools 61-90 (Conversions, Intelligence & Workflows)
test-e2e-suite-3: build-cli
	cd apps/desktop && env -u HTTP_PROXY -u HTTPS_PROXY -u http_proxy -u https_proxy NO_PROXY=localhost,127.0.0.1 no_proxy=localhost,127.0.0.1 ./node_modules/.bin/playwright test tests/e2e_suite_3_conversions_ai.spec.ts $(ARGS)

# Run Playwright with visible headed browser (slowed down for visual observation)
test-e2e-suite-1-watch: build-cli
	cd apps/desktop && env -u HTTP_PROXY -u HTTPS_PROXY -u http_proxy -u https_proxy NO_PROXY=localhost,127.0.0.1 no_proxy=localhost,127.0.0.1 PW_SLOWMO=1000 ./node_modules/.bin/playwright test tests/e2e_suite_1_page_operations.spec.ts --headed

test-e2e-suite-2-watch: build-cli
	cd apps/desktop && env -u HTTP_PROXY -u HTTPS_PROXY -u http_proxy -u https_proxy NO_PROXY=localhost,127.0.0.1 no_proxy=localhost,127.0.0.1 PW_SLOWMO=1000 ./node_modules/.bin/playwright test tests/e2e_suite_2_security_forms.spec.ts --headed

test-e2e-suite-3-watch: build-cli
	cd apps/desktop && env -u HTTP_PROXY -u HTTPS_PROXY -u http_proxy -u https_proxy NO_PROXY=localhost,127.0.0.1 no_proxy=localhost,127.0.0.1 PW_SLOWMO=1000 ./node_modules/.bin/playwright test tests/e2e_suite_3_conversions_ai.spec.ts --headed

# Run Playwright in UI mode to manually step through and test every feature/button
test-e2e-ui:
	cd apps/desktop && npx playwright test --ui

# Real-engine unmocked E2E tests — all 90 tools (visible browser, slow motion, one-by-one)
test-e2e-real-90:
	export PATH="/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && cd apps/desktop && npx playwright test --project=real-engine-90tools --workers=1

test-e2e-real-s1:
	export PATH="/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && cd apps/desktop && npx playwright test e2e_unmocked_suite1_page_ops --project=real-engine-90tools --workers=1

test-e2e-real-s2:
	export PATH="/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && cd apps/desktop && npx playwright test e2e_unmocked_suite2_security_forms --project=real-engine-90tools --workers=1

test-e2e-real-s3:
	export PATH="/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && cd apps/desktop && npx playwright test e2e_unmocked_suite3_conversions_ai --project=real-engine-90tools --workers=1

# Real desktop WebdriverIO E2E tests (WebKitGTK / Wry desktop application window via tauri-driver)
test-desktop-e2e:
	export PATH="/tmp/e2e-tools/bin:/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && export NO_PROXY="127.0.0.1,localhost,::1" && export no_proxy="127.0.0.1,localhost,::1" && unset HTTP_PROXY http_proxy HTTPS_PROXY https_proxy && cd apps/desktop && xvfb-run --auto-servernum ./node_modules/.bin/wdio run wdio.conf.ts

test-desktop-e2e-batch1:
	export PATH="/tmp/e2e-tools/bin:/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && export NO_PROXY="127.0.0.1,localhost,::1" && export no_proxy="127.0.0.1,localhost,::1" && unset HTTP_PROXY http_proxy HTTPS_PROXY https_proxy && cd apps/desktop && xvfb-run --auto-servernum ./node_modules/.bin/wdio run wdio.conf.ts --spec test/specs/batch1.e2e.ts

test-desktop-e2e-batch2:
	export PATH="/tmp/e2e-tools/bin:/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && export NO_PROXY="127.0.0.1,localhost,::1" && export no_proxy="127.0.0.1,localhost,::1" && unset HTTP_PROXY http_proxy HTTPS_PROXY https_proxy && cd apps/desktop && xvfb-run --auto-servernum ./node_modules/.bin/wdio run wdio.conf.ts --spec test/specs/batch2.e2e.ts

test-desktop-e2e-batch3:
	export PATH="/tmp/e2e-tools/bin:/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && export NO_PROXY="127.0.0.1,localhost,::1" && export no_proxy="127.0.0.1,localhost,::1" && unset HTTP_PROXY http_proxy HTTPS_PROXY https_proxy && cd apps/desktop && xvfb-run --auto-servernum ./node_modules/.bin/wdio run wdio.conf.ts --spec test/specs/batch3.e2e.ts

test-desktop-e2e-batch4:
	export PATH="/tmp/e2e-tools/bin:/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && export NO_PROXY="127.0.0.1,localhost,::1" && export no_proxy="127.0.0.1,localhost,::1" && unset HTTP_PROXY http_proxy HTTPS_PROXY https_proxy && cd apps/desktop && xvfb-run --auto-servernum ./node_modules/.bin/wdio run wdio.conf.ts --spec test/specs/batch4.e2e.ts

test-desktop-e2e-batch5:
	export PATH="/tmp/e2e-tools/bin:/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && export NO_PROXY="127.0.0.1,localhost,::1" && export no_proxy="127.0.0.1,localhost,::1" && unset HTTP_PROXY http_proxy HTTPS_PROXY https_proxy && cd apps/desktop && xvfb-run --auto-servernum ./node_modules/.bin/wdio run wdio.conf.ts --spec test/specs/batch5.e2e.ts

test-desktop-e2e-batch6:
	export PATH="/tmp/e2e-tools/bin:/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && export NO_PROXY="127.0.0.1,localhost,::1" && export no_proxy="127.0.0.1,localhost,::1" && unset HTTP_PROXY http_proxy HTTPS_PROXY https_proxy && cd apps/desktop && xvfb-run --auto-servernum ./node_modules/.bin/wdio run wdio.conf.ts --spec test/specs/batch6.e2e.ts

test-desktop-e2e-batch7:
	export PATH="/tmp/e2e-tools/bin:/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && export NO_PROXY="127.0.0.1,localhost,::1" && export no_proxy="127.0.0.1,localhost,::1" && unset HTTP_PROXY http_proxy HTTPS_PROXY https_proxy && cd apps/desktop && xvfb-run --auto-servernum ./node_modules/.bin/wdio run wdio.conf.ts --spec test/specs/batch7.e2e.ts

test-desktop-e2e-batch8:
	export PATH="/tmp/e2e-tools/bin:/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && export NO_PROXY="127.0.0.1,localhost,::1" && export no_proxy="127.0.0.1,localhost,::1" && unset HTTP_PROXY http_proxy HTTPS_PROXY https_proxy && cd apps/desktop && xvfb-run --auto-servernum ./node_modules/.bin/wdio run wdio.conf.ts --spec test/specs/batch8.e2e.ts

test-desktop-e2e-batch9:
	export PATH="/tmp/e2e-tools/bin:/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && export NO_PROXY="127.0.0.1,localhost,::1" && export no_proxy="127.0.0.1,localhost,::1" && unset HTTP_PROXY http_proxy HTTPS_PROXY https_proxy && cd apps/desktop && xvfb-run --auto-servernum ./node_modules/.bin/wdio run wdio.conf.ts --spec test/specs/batch9.e2e.ts

test-desktop-e2e-batch10:
	export PATH="/tmp/e2e-tools/bin:/home/krushna/.nvm/versions/node/v24.12.0/bin:$$PATH" && export NO_PROXY="127.0.0.1,localhost,::1" && export no_proxy="127.0.0.1,localhost,::1" && unset HTTP_PROXY http_proxy HTTPS_PROXY https_proxy && cd apps/desktop && xvfb-run --auto-servernum ./node_modules/.bin/wdio run wdio.conf.ts --spec test/specs/batch10.e2e.ts

# Run conformance tests (requires qpdf, verapdf optional)
.PHONY: test-conformance test-cleanroom-top12 test-cleanroom-all50

# Run Clean-Room Audit for Top 12 Launch Tools
test-cleanroom-top12:
	cargo test --test top12_cleanroom_audit -j 2

# Run Clean-Room Audit for All 50 Tools
test-cleanroom-all50:
	cargo test --test all50_cleanroom_audit -j 2

# Penta-Interface Unmocked E2E Audits (Waves 1 through 8)
.PHONY: test-wave1 test-wave2 test-wave3 test-wave4 test-wave5 test-wave6 test-wave7 test-wave8 test-waves test-waves-all

# Wave 1 Core Launch Suite (Top 12 Tools) E2E Tests
test-wave1: build-cli
	cargo test --test top12_cleanroom_audit -j 2 -- --nocapture

# Wave 2 Penta E2E Tests
test-wave2: build-cli
	cargo test -p paperpilot-mcp --test wave2_mcp_tests -- --nocapture

# Wave 3 AI & Document Synthesis Penta E2E Tests
test-wave3: build-cli
	cargo test -p paperpilot-mcp --test wave3_ai_synthesis_mcp_tests -- --nocapture

# Wave 4 Office Penta E2E Tests
test-wave4: build-cli
	cargo test -p paperpilot-mcp --test wave4_mcp_tests -- --nocapture

# Wave 5 Security, Signatures & Forms Penta E2E Tests
test-wave5: build-cli
	cargo test -p paperpilot-mcp --test wave5_security_forms_mcp_tests -- --nocapture

# Wave 6 Page Operations & Imposition Penta E2E Tests
test-wave6: build-cli
	cargo test -p paperpilot-mcp --test wave6_page_ops_mcp_tests -- --nocapture

# Wave 7 Conversions & Packaging Penta E2E Tests
test-wave7: build-cli
	cargo test -p paperpilot-mcp --test wave7_conversions_mcp_tests -- --nocapture

# Wave 8 Analysis, OCR & Search Penta E2E Tests
test-wave8: build-cli
	cargo test -p paperpilot-mcp --test wave8_analysis_intelligence_mcp_tests -- --nocapture

# Run newly audited parallel waves (Waves 5, 6, 7, 8)
test-waves: test-wave5 test-wave6 test-wave7 test-wave8

# Run all Penta E2E waves sequentially across the entire suite (Waves 1 through 8)
test-waves-all: test-wave1 test-wave2 test-wave3 test-wave4 test-wave5 test-wave6 test-wave7 test-wave8

.PHONY: test-conformance
test-conformance:
	./scripts/verify_pdf_conformance.sh

# Run all tests across the stack
test-all: test-backend test-frontend test-e2e test-edge test-embed test-web test-tri-e2e
	@if command -v qpdf >/dev/null 2>&1; then \
		$(MAKE) test-conformance; \
	else \
		echo "Skipping test-conformance as qpdf is not installed"; \
	fi

# Run Edge Microservice tests
test-edge:
	cd apps/edge && npm run test

# Run Embed Widget tests
test-embed:
	cd apps/embed && npx playwright test

# Run Web Portal tests
test-web:
	cd apps/web && npx playwright test

# Backwards compatibility alias for backend tests
test: test-backend

# Format the Rust and frontend codebase
format:
	cargo fmt --all
	cd apps/desktop && npm run format || true

# Lint the codebase using Clippy and ESLint
lint:
	cargo clippy --workspace --all-targets --all-features -- -D warnings
	cd apps/desktop && npm run lint || true

# Run multi-scanner security audit locally (Semgrep + Cargo Audit + Trivy)
audit:
	@echo "🛡️ Running Semgrep SAST scan..."
	@which semgrep >/dev/null 2>&1 && semgrep scan --config auto --exclude=".github" || echo "Semgrep skipped (not installed)"
	@echo "🛡️ Running Cargo Audit on Rust dependencies (ignoring known transitive-only advisories)..."
	@which cargo-audit >/dev/null 2>&1 || cargo install cargo-audit --locked
	cargo audit --no-fetch --ignore RUSTSEC-2026-0258 --ignore RUSTSEC-2026-0349 --ignore RUSTSEC-2026-0346 || true
	@echo "🛡️ Running Trivy vulnerability scan..."
	@which trivy >/dev/null 2>&1 || curl -sfL https://raw.githubusercontent.com/aquasecurity/trivy/main/contrib/install.sh | sh -s -- -b ~/.cargo/bin
	trivy fs --severity HIGH,CRITICAL --scanners vuln --skip-dirs target Cargo.lock
	@echo "✅ [OK] Audit complete."

# Comprehensive monthly security audit & pentest
.PHONY: security-audit audit-deps audit-sast test-security-dast pentest

security-audit: audit-deps audit-sast test-security-dast
	@echo "🛡️ [OK] All monthly security and pentest checks passed cleanly!"

# 1. Dependency CVE audit (RustSec database + frontend pnpm)
audit-deps:
	@echo "🔍 Checking Rust dependencies against RustSec advisory database..."
	@which cargo-audit >/dev/null 2>&1 || cargo install cargo-audit --locked
	cargo audit --deny warnings --ignore RUSTSEC-2020-0071 --ignore RUSTSEC-2020-0159
	@echo "🔍 Checking frontend production dependencies..."
	@cd apps/desktop && pnpm audit --prod || true

# 2. Static Application Security Testing (SAST)
audit-sast:
	@echo "🔍 Running Semgrep SAST scan for code vulnerabilities..."
	@which semgrep >/dev/null 2>&1 && semgrep scan --config auto --severity ERROR --exclude=".github" || echo "Semgrep skipped (not installed)"

# 3. Dynamic Application Security Testing (DAST) & Ingestion Fuzzing
test-security-dast:
	@echo "🔍 Running Gateway DAST, Fuzzing & Header Enforcement Suite..."
	cargo test -p paperpilot-gateway --test security_dast_test -- --nocapture

# Standalone Python DAST fuzzer against active Gateway
pentest:
	@echo "🚀 Launching live DAST fuzzer against PaperPilot Gateway..."
	python3 scripts/dast_fuzzer.py


# Clean build artifacts
clean:
	cargo clean
	rm -rf apps/desktop/node_modules apps/desktop/.svelte-kit apps/desktop/playwright-report apps/desktop/test-results paperpilot-wasm/pkg

# Clean stale build artifacts older than 30 days and older toolchains via cargo-sweep
clean-sweep:
	@which cargo-sweep >/dev/null 2>&1 || cargo install cargo-sweep
	cargo sweep --installed
	cargo sweep --time 30

# Clean global ~/.cargo registry and git cache safely via cargo-cache
clean-cache:
	@which cargo-cache >/dev/null 2>&1 || cargo install cargo-cache
	cargo cache --trim-all

# Comprehensive system-wide cleanup: project artifacts + stale builds + global ~/.cargo cache
clean-all-cache: clean clean-sweep clean-cache

# Build client-side WebAssembly package
build-wasm:
	wasm-pack build --target web paperpilot-wasm

# Build self-contained air-gapped single-file HTML distribution (Spec 125)
build-portable: build-wasm
	node scripts/build_portable_html.js

# Test portable air-gapped HTML sandbox (asserts 0 network requests)
test-portable: build-portable
	npx --prefix apps/web playwright test tests/portable_html.spec.ts

# Test client-side WebAssembly crate natively
test-wasm:
	cargo test -p paperpilot-wasm

# Check WebAssembly crate compilation
check-wasm:
	cargo check -p paperpilot-wasm --target wasm32-unknown-unknown || cargo check -p paperpilot-wasm

# Run Tri-Interface E2E Test (Legacy Python suite)
test-tri-e2e:
	python3 scripts/test_tri_interface_e2e.py

# Generate Marketing GIFs (Terminal Simulation via Playwright + FFmpeg)
.PHONY: generate-gifs
generate-gifs:
	node scripts/gif_generators/capture.js

# ==============================================================================
# Pure-Rust Penta-Interface E2E Real Semantic Assertions Suite (Spec 031)
# ==============================================================================
.PHONY: test-penta-e2e test-penta-page-ops test-penta-security-forms test-penta-analysis test-penta-conversions test-penta-edge-cases bench-penta-e2e

# Run all 44 tools across all 5 interfaces (CLI, MCP, REST, WASM, Edge) and 4 tiers
test-penta-e2e:
	cargo run -p penta-interface-e2e

# Run Group A: 9 Page Operations tools (180 tests)
test-penta-page-ops:
	cargo run -p penta-interface-e2e -- --group page_ops

# Run Group B: 14 Security, Stamping & Forms tools (280 tests)
test-penta-security-forms:
	cargo run -p penta-interface-e2e -- --group security_forms

# Run Group C: 13 Extraction, Analysis & Optimization tools (260 tests)
test-penta-analysis:
	cargo run -p penta-interface-e2e -- --group analysis

# Run Group D: 8 Document & Office Conversions tools (160 tests)
test-penta-conversions:
	cargo run -p penta-interface-e2e -- --group conversions

# Run Phase 5.9.5: Penta-Interface Edge Cases & Deep Boundary Verification Suite
test-penta-edge-cases:
	cargo run -p penta-interface-e2e -- --group edge_cases


# Run comprehensive 89-tool benchmark suite and update SYSTEM_BENCHMARK_REPORT.md
.PHONY: benchmark bench-system
benchmark bench-system:
	python3 scripts/run_system_benchmark.py

# Run Phase 5.9.6: High-Throughput & Concurrency Performance Benchmark
bench-penta-e2e:
	cargo build --bin paperpilot-mcp --bin paperpilot-cli
	cargo run -p penta-interface-e2e -- --group bench


.PHONY: demo-legal-discovery

# Run Phase 5.9.10: Local AI Agent Legal Discovery Demo
demo-legal-discovery:
	./scripts/run_ai_legal_demo.sh

# ==============================================================================
# Docker Container Targets (Multi-Interface Testing for Any Machine)
# ==============================================================================

# Build the all-interface Docker image
docker-build:
	@mkdir -p data
	docker compose build

# Start the PaperPilot container in background (Gateway + Swagger on :7823)
docker-up:
	@mkdir -p data
	docker compose up -d
	@echo "\nPaperPilot is running!"
	@echo "👉 Open Swagger UI: http://localhost:7823/swagger-ui"
	@echo "👉 Drop files to test into: ./data/"

# Stop the PaperPilot container
docker-down:
	docker compose down

# Stream container runtime logs
docker-logs:
	docker compose logs -f

# Open interactive shell inside the container to test CLI & MCP
docker-shell:
	docker compose exec paperpilot bash || docker exec -it paperpilot bash

# ==============================================================================
# Agent Delegation Targets (Jules Cloud & Local Gemini CLI Dispatchers)
# ==============================================================================
.PHONY: jules-list jules-dry-run jules-submit gemini-list gemini-dry-run gemini-run gemini-pair

# List all pending prompt files available for agent delegation
jules-list gemini-list:
	./scripts/jules_submit.sh --list

# Test and preview the JSON payload sent to the Jules cloud API without dispatching
# Example: make jules-dry-run FILE=prompts/tasks/phase5/P5_9_75_mobile_lean_wasm_and_ocr.txt
jules-dry-run:
	@if [ -z "$(FILE)" ]; then \
		echo "Usage: make jules-dry-run FILE=prompts/tasks/phase5/<prompt-file>.txt"; \
		exit 1; \
	fi
	./scripts/jules_submit.sh --file $(FILE) --dry-run

# Dispatch an async Jules session to generate PR for the specified prompt file
# Example: make jules-submit FILE=prompts/tasks/phase5/P5_9_75_mobile_lean_wasm_and_ocr.txt
jules-submit:
	@if [ -z "$(FILE)" ]; then \
		echo "Usage: make jules-submit FILE=prompts/tasks/phase5/<prompt-file>.txt"; \
		exit 1; \
	fi
	./scripts/jules_submit.sh --file $(FILE)

# Optional SYSTEM_PROMPT flag support (SYSTEM_PROMPT=1 or SYSTEM=1 or SYSTEM=0)
SYSTEM_FLAG :=
ifeq ($(SYSTEM_PROMPT),1)
  SYSTEM_FLAG := --system-prompt
else ifeq ($(SYSTEM),1)
  SYSTEM_FLAG := --system-prompt
else ifeq ($(SYSTEM_PROMPT),0)
  SYSTEM_FLAG := --no-system-prompt
else ifeq ($(SYSTEM),0)
  SYSTEM_FLAG := --no-system-prompt
endif

# Preview prompt execution for local Gemini CLI pair programmer
gemini-dry-run:
	@if [ -z "$(FILE)" ]; then \
		echo "Usage: make gemini-dry-run FILE=<prompt-file>.txt [SYSTEM=1]"; \
		exit 1; \
	fi
	./scripts/gemini_pair.sh --file $(FILE) --dry-run $(SYSTEM_FLAG) $(EXTRA_ARGS)

# Run local Gemini CLI autonomously on the specified prompt
gemini-run:
	@if [ -z "$(FILE)" ]; then \
		echo "Usage: make gemini-run FILE=<prompt-file>.txt [SYSTEM=1]"; \
		exit 1; \
	fi
	./scripts/gemini_pair.sh --file $(FILE) $(SYSTEM_FLAG) $(EXTRA_ARGS)

# Launch interactive pair programming session with Gemini CLI
gemini-pair:
	@if [ -z "$(FILE)" ]; then \
		echo "Usage: make gemini-pair FILE=<prompt-file>.txt [SYSTEM=1]"; \
		exit 1; \
	fi
	./scripts/gemini_pair.sh --file $(FILE) --interactive $(SYSTEM_FLAG) $(EXTRA_ARGS)


# Penta-Scaffold Code Generator
new-tool:
	cargo run -p penta-scaffold -- --name $(NAME) --title "$(TITLE)" --category $(CATEGORY) --icon "$(ICON)" --input-format $(IN) --output-format $(OUT) --description "$(DESC)"

# Inspect all files referencing an existing tool across Core, CLI, MCP, Gateway, Python, UI, WASM, Edge, and Docs
tool-files:
	@if [ -z "$(NAME)" ]; then \
		echo "Usage: make tool-files NAME=pdf_to_markdown"; \
		exit 1; \
	fi
	@echo "=== Files referencing '$(NAME)' ==="
	@for dir in paperpilot-pdf/src paperpilot-cli/src paperpilot-mcp/src paperpilot-gateway/src paperpilot-py/src paperpilot-py/python paperpilot-wasm/src apps/edge/src apps/desktop/src apps/web/src apps/docs/src; do \
		matches=$$(git grep -l -- "$(NAME)" "$$dir" 2>/dev/null || true); \
		if [ -n "$$matches" ]; then \
			echo ""; \
			echo "[$$dir]"; \
			echo "$$matches" | sed 's/^/  - /'; \
		fi; \
	done

# Real 8-PDF complex corpus regression E2E (6 arXiv papers + 2 Postext 2-col magazines)
test-corpus:
	cargo test -j 4 -p paperpilot-pdf --test real_arxiv_corpus_e2e -- --nocapture
	cargo test -j 4 -p paperpilot-pdf --test postext_headers_e2e -- --nocapture

# Automated Release Version Bumper (e.g. make bump-version VERSION=0.8.2)
bump-version:
	@if [ -z "$(VERSION)" ]; then \
		echo "Usage: make bump-version VERSION=0.8.2"; \
		exit 1; \
	fi
	@chmod +x scripts/bump_version.sh
	./scripts/bump_version.sh $(VERSION)


# Local Security Scans & CI Prerequisites Check
ci-check:
	@echo "==> 1. Checking Workspace Compilation (-j 4)..."
	cargo check --workspace --all-targets --all-features -j 4
	@echo "==> 2. Checking Desktop Vitest Suite..."
	pnpm --dir apps/desktop test
	@echo "==> 3. Checking Web UI Typecheck & Build..."
	pnpm --dir apps/web check && pnpm --dir apps/web build
	@echo "==> 4. Checking Docs Portal Build..."
	pnpm --dir apps/docs build
	@echo "==> 5. Running Regression Test Suites..."
	cargo test -p paperpilot-cli --test form_fill_regression -j 4 2>/dev/null || cargo test -p paperpilot-pdf --test form_fill_regression -j 4
	@echo "==> All local CI checks passed!"

test-slm-local:
	cargo test -p paperpilot-pdf --lib operations::conversion::tests::test_pdf_to_pptx -j 4

test-workflows-local:
	cargo test -p paperpilot-pdf --test workflow_engine_regression -j 4 2>/dev/null || cargo test -p paperpilot-pdf -j 4

zap-scan-local:
	@chmod +x scripts/run_zap_local.sh
	./scripts/run_zap_local.sh

# Secret & Credential Leak Scanner (TruffleHog)
secret-scan-local:
	@chmod +x scripts/run_secrets_scan.sh
	./scripts/run_secrets_scan.sh

trufflehog-scan: secret-scan-local

# Aggressive Container & Disk Cleanup (Protects 14GB Disk Budget)
podman-clean:
	@echo "==> Cleaning Podman stopped containers, volumes, and dangling images..."
	@if command -v podman >/dev/null 2>&1; then \
		podman container prune -f 2>/dev/null || true; \
		podman volume prune -f 2>/dev/null || true; \
		podman image prune -f 2>/dev/null || true; \
		echo "==> Podman pruned successfully."; \
	fi
	@if command -v docker >/dev/null 2>&1; then \
		docker container prune -f 2>/dev/null || true; \
		docker volume prune -f 2>/dev/null || true; \
		docker image prune -f 2>/dev/null || true; \
	fi

podman-clean-all: podman-clean
	@echo "==> Deep-cleaning all unused images and build caches..."
	@if command -v podman >/dev/null 2>&1; then \
		podman system prune -a -f --volumes 2>/dev/null || true; \
		echo "==> All unused Podman layers removed."; \
	fi
	@if command -v docker >/dev/null 2>&1; then \
		docker system prune -a -f --volumes 2>/dev/null || true; \
	fi

# GitHub Release Download Statistics
stats:
	@python3 scripts/release_stats.py

stats-watch:
	@watch -n 1800 python3 scripts/release_stats.py








# Pre-push CodeRabbit-style static review check
review-check:
	cargo clippy --offline -p paperpilot-py -j 4 --no-deps -- -D warnings
	cargo check --offline -j 4 -p penta-interface-e2e -p paperpilot-wasm -p paperpilot-mcp -p paperpilot-gateway -p paperpilot-cli
	# Prerequisite: rustup target add wasm32-unknown-unknown
	cargo check --offline -j 4 --target wasm32-unknown-unknown -p paperpilot-wasm
	cargo test --offline -j 4 -p paperpilot-pdf --lib
	cargo test --offline -j 4 -p paperpilot-cli --lib
	cargo test --offline -j 4 -p paperpilot-mcp --lib
	@if command -v mypy >/dev/null 2>&1; then \
		mypy paperpilot-py/paperpilot.pyi paperpilot-py/python/; \
	else \
		python3 -m py_compile paperpilot-py/paperpilot.pyi; \
		find paperpilot-py/python -name '*.py' -exec python3 -m py_compile {} +; \
	fi
	npm --prefix packages/obsidian-paperpilot run typecheck
	npm --prefix apps/web run build
	@if [ -d apps/desktop/node_modules ]; then npm --prefix apps/desktop run check; fi

BASE ?= main
HEAD ?= HEAD
ai-review:
	python3 scripts/ai_review.py --base $(BASE) --head $(HEAD)

# Run PR-Agent locally against a GitHub PR using Cloudflare Workers AI (OpenAI-compatible API)
# Usage: make pr-agent-review PR_URL=https://github.com/KrushnaVardhanReddy/PaperPilot/pull/423
pr-agent-review:
	@python3 -c "import os, subprocess, sys; \
		from pathlib import Path; \
		[os.environ.setdefault(k.strip(), v.strip().strip('\"').strip(\"'\")) for n in ('.env', '.env.local') if Path(n).is_file() for l in Path(n).read_text().splitlines() if l.strip() and not l.strip().startswith('#') and '=' in l for k, v in [l.split('=', 1)]]; \
		acct = os.environ.get('CLOUDFLARE_ACCOUNT_ID') or os.environ.get('CF_ACCOUNT_ID', ''); \
		tok = os.environ.get('CLOUDFLARE_API_TOKEN') or os.environ.get('CF_API_TOKEN') or os.environ.get('OPENAI_API_KEY', ''); \
		base = os.environ.get('CLOUDFLARE_AI_BASE_URL') or os.environ.get('OPENAI_BASE_URL') or os.environ.get('LLM_BASE_URL') or (f'https://api.cloudflare.com/client/v4/accounts/{acct}/ai/v1' if acct else ''); \
		pr = os.environ.get('PR_URL', ''); \
		gh_tok = os.environ.get('GITHUB__USER_TOKEN') or os.environ.get('GITHUB_TOKEN') or os.environ.get('GH_TOKEN') or (subprocess.check_output(['gh', 'auth', 'token'], text=True).strip() if os.system('command -v gh >/dev/null 2>&1') == 0 else ''); \
		assert base and tok, 'Missing Cloudflare/OpenAI AI credentials in .env'; \
		assert pr, 'Pass PR_URL=https://github.com/.../pull/123'; \
		assert gh_tok, 'Missing GITHUB_TOKEN / GH_TOKEN in .env (or gh auth login)'; \
		env = {**os.environ, 'OPENAI__API_BASE': base.rstrip('/'), 'OPENAI__KEY': tok, 'GITHUB__USER_TOKEN': gh_tok, 'CONFIG__CUSTOM_MODEL_MAX_TOKENS': '32768'}; \
		env.setdefault('CONFIG__MODEL', 'openai/@cf/qwen/qwen2.5-coder-32b-instruct'); \
		sys.exit(subprocess.call(['pr-agent', '--pr_url', pr, 'review'], env=env))"
