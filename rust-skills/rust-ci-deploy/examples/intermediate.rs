// ============================================================================
// rust-ci-deploy — Intermediate 範例
// 完整 CI Pipeline：matrix build + coverage + security audit + caching
// ============================================================================
//
// 此範例包含生產級 CI 設定：多平台矩陣建置、程式碼覆蓋率、安全稽核、
// GitLab CI 設定、以及 deny.toml 安全策略。

/// 完整 GitHub Actions CI — 含矩陣建置、覆蓋率、安全稽核
const GITHUB_ACTIONS_FULL: &str = r#"
# .github/workflows/ci.yml
# 生產級 Rust CI Pipeline
name: CI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]
  # 每週一自動執行安全掃描
  schedule:
    - cron: "0 0 * * 1"

env:
  CARGO_TERM_COLOR: always
  RUSTFLAGS: "-Dwarnings"

# 取消同一 PR 的舊執行
concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: true

jobs:
  # ── 階段 1：格式與 Lint ──
  check:
    name: Format & Lint
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all --check
      - run: cargo clippy --all-targets --all-features

  # ── 階段 2：多平台測試矩陣 ──
  test:
    name: Test (${{ matrix.os }}, ${{ matrix.rust }})
    needs: check
    strategy:
      fail-fast: false
      matrix:
        include:
          # Linux — stable + MSRV
          - os: ubuntu-latest
            rust: stable
          - os: ubuntu-latest
            rust: "1.75.0"
          # macOS — stable
          - os: macos-latest
            rust: stable
          # Windows — stable
          - os: windows-latest
            rust: stable
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@master
        with:
          toolchain: ${{ matrix.rust }}
      - uses: Swatinem/rust-cache@v2
        with:
          key: ${{ matrix.os }}-${{ matrix.rust }}
      - run: cargo test --all-features --workspace

  # ── 階段 3：程式碼覆蓋率 ──
  coverage:
    name: Code Coverage
    needs: check
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: llvm-tools-preview
      - uses: taiki-e/install-action@cargo-llvm-cov
      - uses: Swatinem/rust-cache@v2
      # 產生 lcov 格式覆蓋率報告
      - name: Generate coverage
        run: cargo llvm-cov --all-features --workspace --lcov --output-path lcov.info
      # 上傳到 Codecov
      - uses: codecov/codecov-action@v4
        with:
          token: ${{ secrets.CODECOV_TOKEN }}
          files: lcov.info
          fail_ci_if_error: false

  # ── 階段 4：安全稽核 ──
  security:
    name: Security Audit
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      # cargo-audit：檢查已知 CVE
      - uses: taiki-e/install-action@cargo-audit
      - run: cargo audit
      # cargo-deny：授權 + 依賴策略檢查
      - uses: taiki-e/install-action@cargo-deny
      - run: cargo deny check advisories licenses bans sources
"#;

/// GitLab CI 完整設定
const GITLAB_CI_FULL: &str = r#"
# .gitlab-ci.yml
# 完整 Rust CI — GitLab 版本
image: rust:1.82-slim

variables:
  CARGO_HOME: "${CI_PROJECT_DIR}/.cargo"
  RUSTFLAGS: "-Dwarnings"

# 全域快取策略
cache:
  key:
    files:
      - Cargo.lock
    prefix: "${CI_JOB_NAME}"
  paths:
    - .cargo/registry/
    - .cargo/git/
    - target/

stages:
  - check
  - test
  - security
  - coverage

# ── 格式與 Lint ──
fmt-clippy:
  stage: check
  before_script:
    - rustup component add rustfmt clippy
  script:
    - cargo fmt --all --check
    - cargo clippy --all-targets --all-features -- -D warnings

# ── 多版本測試 ──
test:
  stage: test
  needs: ["fmt-clippy"]
  script:
    - cargo test --all-features --workspace --verbose
  parallel:
    matrix:
      - RUST_IMAGE: ["rust:1.82-slim", "rust:1.75-slim"]
  image: $RUST_IMAGE

# ── 安全掃描 ──
audit:
  stage: security
  before_script:
    - cargo install cargo-audit --locked
  script:
    - cargo audit
  allow_failure: true

# ── 覆蓋率 ──
coverage:
  stage: coverage
  needs: ["test"]
  before_script:
    - rustup component add llvm-tools-preview
    - cargo install cargo-llvm-cov --locked
  script:
    - cargo llvm-cov --all-features --workspace --lcov --output-path lcov.info
  artifacts:
    reports:
      coverage_report:
        coverage_format: cobertura
        path: lcov.info
"#;

/// cargo-deny 完整設定模板
const DENY_TOML: &str = r#"
# deny.toml — 依賴安全與授權策略
# 文件：https://embarkstudios.github.io/cargo-deny/

# ── 已知漏洞檢查 ──
[advisories]
# 發現漏洞時的行為：deny（失敗）/ warn（警告）/ allow（忽略）
vulnerability = "deny"
# 未維護的 crate
unmaintained = "warn"
# 撤回的版本
yanked = "deny"

# ── 授權合規檢查 ──
[licenses]
# 允許的授權清單（涵蓋大多數開源授權）
allow = [
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Unicode-3.0",
    "Zlib",
    "CC0-1.0",
    "MPL-2.0",
]
# 未標示授權的 crate
unlicensed = "deny"
# 預設信心閾值
confidence-threshold = 0.8

# ── 依賴禁用規則 ──
[bans]
# 同一 crate 存在多個版本時的行為
multiple-versions = "warn"
# 明確禁止的 crate（例如不安全或有替代方案的）
deny = [
    # 偏好 rustls 而非 openssl（減少 C 依賴）
    { name = "openssl", wrappers = ["openssl-sys"] },
]

# ── 來源限制 ──
[sources]
# 禁止使用非 crates.io 的 registry
unknown-registry = "deny"
# 禁止直接使用 git 依賴（確保可重現性）
unknown-git = "deny"
# 允許的 git 組織（如需 git 依賴）
# allow-git = ["https://github.com/myorg"]
"#;

/// Swatinem/rust-cache 進階設定說明
const CACHE_ADVANCED_NOTES: &str = r#"
# rust-cache 進階設定筆記
#
# 1. 快取 key 策略：
#    - 基本：使用 matrix.os 區分作業系統
#    - 進階：加入 hashFiles('**/Cargo.lock') 確保依賴變更時清除快取
#
# 2. 快取範圍：
#    - ~/.cargo/registry — crate 原始碼
#    - ~/.cargo/git — git 依賴
#    - target/ — 編譯產物（最大宗）
#
# 3. 常見問題：
#    - 快取過大導致上傳/下載慢 → 設定 cache-on-failure: false
#    - workspace 多個 crate → 設定 workspaces 參數
#    - 需要快取安裝的 CLI 工具 → 加入 cache-directories
#
# 4. 快取失效時機：
#    - Cargo.lock 變更（依賴新增/更新）
#    - Rust 工具鏈版本變更
#    - 超過 GitHub Actions 10GB 快取限制（LRU 淘汰）
#
# 5. 建議 YAML：
#    - uses: Swatinem/rust-cache@v2
#      with:
#        key: ${{ matrix.os }}-${{ matrix.rust }}
#        cache-on-failure: true
#        cache-directories: |
#          ~/.cargo/bin/
"#;

fn main() {
    println!("=== 完整 GitHub Actions CI Pipeline ===");
    println!("{GITHUB_ACTIONS_FULL}");

    println!("\n=== GitLab CI 完整設定 ===");
    println!("{GITLAB_CI_FULL}");

    println!("\n=== deny.toml 設定模板 ===");
    println!("{DENY_TOML}");

    println!("\n=== 快取進階筆記 ===");
    println!("{CACHE_ADVANCED_NOTES}");
}
