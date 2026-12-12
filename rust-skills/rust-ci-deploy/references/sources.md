# rust-ci-deploy 參考來源

## 官方與核心工具文件

1. **dtolnay/rust-toolchain** — GitHub Actions 設定 Rust 工具鏈的標準 Action
   - https://github.com/dtolnay/rust-toolchain
   - 摘要：取代已棄用的 `actions-rs/toolchain`，支援 stable/nightly/MSRV 指定、component 安裝

2. **Swatinem/rust-cache** — Rust 專用 CI 快取 Action
   - https://github.com/Swatinem/rust-cache
   - 摘要：自動快取 `~/.cargo/registry`、`~/.cargo/git`、`target/`，支援 workspace 與多 job 快取隔離

3. **cargo-dist 官方文件** — 跨平台二進位發布工具
   - https://opensource.axo.dev/cargo-dist/
   - 摘要：自動產生 GitHub Actions release workflow，支援 shell/powershell/homebrew installer 產生

4. **cargo-release 官方文件** — 版本管理與自動發布工具
   - https://github.com/crate-ci/cargo-release
   - 摘要：自動化 version bump → changelog 更新 → git commit → tag → push → crates.io publish

5. **cross-rs** — Docker 化交叉編譯工具
   - https://github.com/cross-rs/cross
   - 摘要：透過預建 Docker 映像提供交叉編譯環境，無需手動安裝目標平台工具鏈

## 安全稽核工具

6. **cargo-audit** — 依賴 CVE 掃描
   - https://github.com/rustsec/rustsec/tree/main/cargo-audit
   - 摘要：掃描 Cargo.lock 中的依賴是否有已知漏洞（使用 RustSec Advisory Database）

7. **cargo-deny** — 依賴授權與安全策略檢查
   - https://embarkstudios.github.io/cargo-deny/
   - 摘要：檢查授權合規、重複依賴、特定 crate 禁用、來源限制

## CI/CD 參考指南

8. **GitHub Actions — Rust 官方範例**
   - https://github.com/actions/starter-workflows/blob/main/ci/rust.yml
   - 摘要：GitHub 官方提供的 Rust CI starter workflow

9. **GitLab CI — Rust 範本**
   - https://gitlab.com/gitlab-org/gitlab/-/blob/master/lib/gitlab/ci/templates/Rust.gitlab-ci.yml
   - 摘要：GitLab 官方 Rust CI 模板，含快取策略與多階段流程

10. **taiki-e/install-action** — CI 快速安裝 Rust 工具
    - https://github.com/taiki-e/install-action
    - 摘要：快速安裝 cargo-llvm-cov、cargo-audit、cross 等 CLI 工具，不經 `cargo install` 編譯

## Docker 與部署

11. **Docker 官方 Rust 映像** — rust:latest / rust:slim
    - https://hub.docker.com/_/rust
    - 摘要：官方 Rust 編譯映像，slim 變體適合 CI；搭配 multi-stage 可產生極小執行映像

12. **cargo-llvm-cov** — 程式碼覆蓋率工具
    - https://github.com/taiki-e/cargo-llvm-cov
    - 摘要：基於 LLVM 的覆蓋率工具，輸出 lcov/html/json 格式，可整合 Codecov / Coveralls

## 社群文章與最佳實踐

13. **Rust CI Best Practices (2024/2025)**
    - https://blog.rust-lang.org/inside-rust/
    - 摘要：Rust 官方部落格持續更新的 CI 最佳實踐建議

14. **Optimizing Rust CI Build Times**
    - https://matklad.github.io/2021/09/04/fast-rust-builds.html
    - 摘要：matklad（rust-analyzer 作者）的 Rust 編譯加速策略，含 CI 快取與增量建置技巧
