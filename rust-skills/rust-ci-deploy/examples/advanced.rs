// ============================================================================
// rust-ci-deploy — Advanced 範例
// cargo-dist 設定 + cross-compilation + Docker multi-stage + release automation
// ============================================================================
//
// 此範例涵蓋完整的發布自動化流程：
//   1. cargo-dist 自動產生跨平台 binary 發布
//   2. cross-compilation CI workflow
//   3. Docker multi-stage build（glibc 與 musl 兩種版本）
//   4. cargo-release 版本管理流程
//   5. 完整 release pipeline 整合

/// cargo-dist 自動產生的 Release Workflow（簡化版）
/// 實際使用時由 `cargo dist generate` 自動產生
const CARGO_DIST_RELEASE_WORKFLOW: &str = r#"
# .github/workflows/release.yml
# 由 cargo-dist 產生，在推送 tag 時觸發
name: Release

permissions:
  contents: write

on:
  push:
    tags:
      - "v*.*.*"

jobs:
  # ── 規劃階段：決定要建置哪些 target ──
  plan:
    runs-on: ubuntu-latest
    outputs:
      tag: ${{ steps.plan.outputs.tag }}
      val: ${{ steps.plan.outputs.val }}
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0
      - name: Install cargo-dist
        uses: taiki-e/install-action@cargo-dist
      - name: Run cargo-dist plan
        id: plan
        run: |
          cargo dist plan --tag=${{ github.ref_name }} --output-format=json > plan.json
          echo "tag=${{ github.ref_name }}" >> "$GITHUB_OUTPUT"
          echo "val=$(cat plan.json)" >> "$GITHUB_OUTPUT"

  # ── 建置階段：跨平台編譯 ──
  build:
    needs: plan
    strategy:
      fail-fast: false
      matrix:
        include:
          # Linux x64
          - os: ubuntu-latest
            target: x86_64-unknown-linux-gnu
          # macOS Intel
          - os: macos-latest
            target: x86_64-apple-darwin
          # macOS Apple Silicon
          - os: macos-latest
            target: aarch64-apple-darwin
          # Windows x64
          - os: windows-latest
            target: x86_64-pc-windows-msvc
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.target }}
      - uses: Swatinem/rust-cache@v2
        with:
          key: release-${{ matrix.target }}
      - name: Build release binary
        run: cargo build --release --target ${{ matrix.target }}
      - name: Upload artifacts
        uses: actions/upload-artifact@v4
        with:
          name: binary-${{ matrix.target }}
          path: |
            target/${{ matrix.target }}/release/myapp
            target/${{ matrix.target }}/release/myapp.exe

  # ── 發布階段：建立 GitHub Release ──
  publish:
    needs: build
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/download-artifact@v4
        with:
          path: artifacts/
      - name: Create GitHub Release
        uses: softprops/action-gh-release@v2
        with:
          tag_name: ${{ github.ref_name }}
          generate_release_notes: true
          files: artifacts/**/*
"#;

/// 交叉編譯專用 CI Workflow
const CROSS_COMPILATION_WORKFLOW: &str = r#"
# .github/workflows/cross-build.yml
# 使用 cross-rs 進行多架構交叉編譯
name: Cross Build

on:
  push:
    tags: ["v*"]

jobs:
  cross-build:
    name: Build (${{ matrix.target }})
    strategy:
      fail-fast: false
      matrix:
        include:
          # Linux ARM64（Raspberry Pi 4, AWS Graviton）
          - target: aarch64-unknown-linux-gnu
            os: ubuntu-latest
          # Linux ARMv7（Raspberry Pi 2/3）
          - target: armv7-unknown-linux-gnueabihf
            os: ubuntu-latest
          # Linux x64 靜態連結（Alpine, scratch Docker 映像）
          - target: x86_64-unknown-linux-musl
            os: ubuntu-latest
          # Linux ARM64 靜態連結
          - target: aarch64-unknown-linux-musl
            os: ubuntu-latest
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - name: Install cross
        uses: taiki-e/install-action@cross
      # 使用 cross 編譯（自動拉取對應的 Docker 映像）
      - name: Build with cross
        run: cross build --release --target ${{ matrix.target }}
      # 壓縮並上傳產物
      - name: Archive binary
        run: |
          cd target/${{ matrix.target }}/release
          tar czf ../../../myapp-${{ matrix.target }}.tar.gz myapp
      - uses: actions/upload-artifact@v4
        with:
          name: myapp-${{ matrix.target }}
          path: myapp-${{ matrix.target }}.tar.gz
"#;

/// Docker Multi-Stage Build — glibc 版本（通用）
const DOCKERFILE_GLIBC: &str = r#"
# Dockerfile — glibc 版本（適用 Debian/Ubuntu 基底映像）
# 最終映像大約 80-120MB

# === 階段 1：建置 ===
FROM rust:1.82-slim AS builder
WORKDIR /app

# 安裝建置時需要的系統依賴
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# 利用 Docker 層快取：先建置依賴
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

# 再建置應用程式本身
COPY src/ src/
RUN touch src/main.rs && cargo build --release

# === 階段 2：執行 ===
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# 建立非 root 使用者
RUN useradd --create-home --shell /bin/bash appuser
USER appuser

COPY --from=builder /app/target/release/myapp /usr/local/bin/myapp

EXPOSE 8080
ENTRYPOINT ["myapp"]
"#;

/// Docker Multi-Stage Build — musl 靜態連結版本（極小映像）
const DOCKERFILE_MUSL: &str = r#"
# Dockerfile.musl — 靜態連結版本（FROM scratch，映像 < 20MB）
# 適合不需要系統函式庫的純 Rust 應用

# === 階段 1：建置（使用 musl 靜態連結）===
FROM rust:1.82-slim AS builder

# 安裝 musl 工具鏈
RUN apt-get update && apt-get install -y musl-tools && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-unknown-linux-musl

WORKDIR /app

# 依賴快取層
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release --target x86_64-unknown-linux-musl
RUN rm -rf src

# 建置應用程式
COPY src/ src/
RUN touch src/main.rs && cargo build --release --target x86_64-unknown-linux-musl

# === 階段 2：極小執行映像（FROM scratch）===
FROM scratch

# 若需要 HTTPS，複製 CA 憑證
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/

COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/myapp /myapp

EXPOSE 8080
ENTRYPOINT ["/myapp"]
"#;

/// cargo-dist 初始化設定（Cargo.toml 片段）
const CARGO_DIST_CONFIG: &str = r#"
# Cargo.toml — cargo-dist 設定
# 執行 `cargo dist init` 可互動式產生以下設定

[package]
name = "myapp"
version = "1.0.0"
edition = "2021"
rust-version = "1.75.0"
description = "My awesome Rust application"
license = "MIT OR Apache-2.0"
repository = "https://github.com/user/myapp"

# cargo-dist 設定
[workspace.metadata.dist]
# cargo-dist 版本（由 init 自動填入）
cargo-dist-version = "0.27.0"
# 使用 GitHub Actions 作為 CI
ci = "github"
# 安裝方式（shell = Unix curl 腳本, powershell = Windows 腳本）
installers = ["shell", "powershell", "homebrew"]
# 目標平台
targets = [
    "aarch64-apple-darwin",       # macOS Apple Silicon
    "x86_64-apple-darwin",        # macOS Intel
    "x86_64-unknown-linux-gnu",   # Linux x64
    "x86_64-unknown-linux-musl",  # Linux x64 靜態
    "x86_64-pc-windows-msvc",     # Windows x64
]
# Homebrew tap 倉庫（需先建立）
tap = "user/homebrew-tap"
publish-jobs = ["homebrew"]
# 是否包含 Rust 工具鏈資訊
include-toolchain-info = true
"#;

/// cargo-release 設定與使用流程
const CARGO_RELEASE_CONFIG: &str = r#"
# Cargo.toml — cargo-release 設定

[workspace.metadata.release]
# 是否簽署 commit 與 tag（需要 GPG 設定）
sign-commit = false
sign-tag = false
# 推送到哪個 remote
push-remote = "origin"
# 版本 commit 訊息模板
pre-release-commit-message = "chore: release v{{version}}"
# Tag 訊息模板
tag-message = "v{{version}}"
# Tag 前綴（空字串 = v1.0.0 格式）
tag-prefix = ""
# 自動更新 CHANGELOG.md
pre-release-replacements = [
    {
        file = "CHANGELOG.md",
        search = "## \\[Unreleased\\]",
        replace = "## [Unreleased]\n\n## [{{version}}] - {{date}}"
    },
    {
        file = "README.md",
        search = "myapp = \"[^\"]+\"",
        replace = "myapp = \"{{version}}\""
    },
]

# ── 使用流程 ──
#
# 1. 安裝：
#    cargo install cargo-release
#
# 2. 先測試（dry-run，不實際執行任何動作）：
#    cargo release patch --dry-run
#    cargo release minor --dry-run
#    cargo release major --dry-run
#
# 3. 正式發布：
#    cargo release patch --execute
#    # 自動執行：version bump → CHANGELOG 更新 → commit → tag → push → publish
#
# 4. 搭配 cargo-dist：
#    - cargo-release 推送 tag 後
#    - GitHub Actions 觸發 cargo-dist release workflow
#    - 自動建置跨平台 binary 並發布到 GitHub Releases
#
# 5. Workspace 多 crate 發布順序：
#    cargo release patch --execute --package core
#    cargo release patch --execute --package cli
"#;

/// cross-rs 進階設定（Cross.toml）
const CROSS_TOML_CONFIG: &str = r#"
# Cross.toml — cross-rs 自訂設定
# 放在專案根目錄

# 全域設定
[build.env]
passthrough = [
    "RUST_LOG",
    "DATABASE_URL",
]

# 針對特定 target 的設定
[target.aarch64-unknown-linux-gnu]
# 自訂 Docker 映像（若需要額外系統依賴）
# image = "ghcr.io/myorg/cross-aarch64:latest"
# 掛載額外目錄
# volumes = ["XDG_DATA_HOME"]
pre-build = [
    "dpkg --add-architecture arm64",
    "apt-get update && apt-get install -y libssl-dev:arm64"
]

[target.x86_64-unknown-linux-musl]
pre-build = [
    "apt-get update && apt-get install -y musl-tools"
]
"#;

/// 完整 Release Pipeline 腳本（整合 cargo-release + cargo-dist）
const RELEASE_SCRIPT: &str = r#"
#!/usr/bin/env bash
# release.sh — 完整發布流程腳本
# 用法：./release.sh [patch|minor|major]

set -euo pipefail

BUMP_LEVEL="${1:-patch}"

echo "=== 準備發布 ($BUMP_LEVEL) ==="

# 步驟 1：確認工作目錄乾淨
if ! git diff --quiet HEAD; then
    echo "錯誤：有未提交的變更"
    exit 1
fi

# 步驟 2：執行完整檢查
echo "--- 執行格式檢查 ---"
cargo fmt --all --check

echo "--- 執行 Clippy ---"
cargo clippy --all-targets --all-features -- -D warnings

echo "--- 執行測試 ---"
cargo test --all-features --workspace

echo "--- 執行安全掃描 ---"
cargo audit
cargo deny check

# 步驟 3：Dry-run 確認
echo "--- Dry-run 預覽 ---"
cargo release "$BUMP_LEVEL" --dry-run

read -rp "確認發布？ (y/N) " confirm
if [[ "$confirm" != "y" ]]; then
    echo "已取消"
    exit 0
fi

# 步驟 4：執行發布
# cargo-release 會自動：更新版本 → commit → tag → push
cargo release "$BUMP_LEVEL" --execute

echo "=== 發布完成 ==="
echo "GitHub Actions 將自動觸發 cargo-dist 建置跨平台 binary"
echo "請到 GitHub Releases 頁面確認發布狀態"
"#;

fn main() {
    println!("=== cargo-dist Release Workflow ===");
    println!("{CARGO_DIST_RELEASE_WORKFLOW}");

    println!("\n=== Cross-Compilation Workflow ===");
    println!("{CROSS_COMPILATION_WORKFLOW}");

    println!("\n=== Dockerfile (glibc) ===");
    println!("{DOCKERFILE_GLIBC}");

    println!("\n=== Dockerfile (musl — scratch) ===");
    println!("{DOCKERFILE_MUSL}");

    println!("\n=== cargo-dist Cargo.toml 設定 ===");
    println!("{CARGO_DIST_CONFIG}");

    println!("\n=== cargo-release 設定與流程 ===");
    println!("{CARGO_RELEASE_CONFIG}");

    println!("\n=== Cross.toml 設定 ===");
    println!("{CROSS_TOML_CONFIG}");

    println!("\n=== Release 腳本 ===");
    println!("{RELEASE_SCRIPT}");
}
