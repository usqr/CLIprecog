# TODO — Auth removal (WIP on `chore/remove-login`)

## Status
✅ Workspace `cargo check --workspace --tests` clean.
✅ `cargo build --release --workspace` clean (warnings only, 4m 29s).
✅ `pnpm install && pnpm -r build` — dashboard + autocomplete packages build.
✅ `precog install --no-confirm`, `precog setup --no-confirm`, `precog doctor` — no login gate, exit 0.
Pending: autocomplete interactive smoke (requires new shell session).

## Completed this session
- `fig_telemetry` — gutted CW client + `fig_auth::builder_id_token` tagging; dropped `amzn-codewhisperer-client` dep
- `fig_telemetry_core` — removed `From<SuggestionState> for amzn_codewhisperer_client::types::SuggestionState`; dropped `amzn-codewhisperer-client` dep
- `proto/fig.proto` — removed Auth*, Codewhisperer*, ListAvailableProfiles*, SetProfile*, UserLogout*, Profile messages
- `proto/local.proto` — removed Login/Logout commands
- `fig_desktop_api` — deleted requests/{auth,codewhisperer,profile}.rs; stripped handler match arms; removed `user_logged_in_callback`/`user_logout` trait methods
- `fig_ipc` — removed `login_command`/`logout_command`
- `figterm` — removed `inline` module + `on_prompt`; inline shell completion requests now warn-and-drop
- `q_cli`
  - deleted `cli/user.rs` and `tests/cli_user.rs`
  - removed `cli/internal/inline_shell_completion` + `InlineShellCompletion`/`InlineShellCompletionAccept` subcommands
  - stripped `fig_auth`/`fig_api_client` refs from `cli/{mod,installation,settings,uninstall,init,doctor/{mod,checks/{midway,sshd_config}},debug/mod}.rs` and `util/mod.rs`
  - dropped `amzn-codewhisperer-client` / `amzn-codewhisperer-streaming-client` workspace deps
- `fig_desktop` — deleted `auth_watcher`, `request/user.rs`; stripped `is_logged_in`/LOGIN_PATH/LOGIN_MENU_ID; simplified tray + dashboard onboarding gate
- `fig_settings`
  - deleted `migrations/005_auth_table.sql`; dropped from MIGRATIONS list
  - removed `get_auth_value`/`set_auth_value`/`unset_auth_value`/`is_auth_value_set` + `AUTH_TABLE_NAME` const + tests
  - dropped writes to `desktop.completedOnboarding` and read of `desktop.auth-watcher.logged-in`
- Dashboard (TS)
  - deleted `components/installs/modal/login/`, `hooks/store/useAuth.ts`, `api-bindings/src/{auth,codewhisperer,profile,user}.ts`
  - stripped `Auth`/`Codewhisperer`/`Profile`/`User` namespaces from `api-bindings/src/index.ts`
  - rewrote `pages/settings/preferences.tsx`, `pages/terminal/inline.tsx`, `lib/store.ts`, `App.tsx` to remove auth concepts
  - stripped broken send funcs + imports from `api-bindings/src/requests.ts`
- Deleted unused crates: `amzn-codewhisperer-client`, `amzn-codewhisperer-streaming-client`, `amzn-consolas-client`, `amzn-qdeveloper-streaming-client`; removed from workspace deps

## Verification still to run
- Autocomplete interactive smoke (open a fresh shell with the new binary on PATH; the `precog doctor` "terminal not running with latest integration" warning will clear on restart).

---

# TODO — Amazon de-branding follow-ups

The desktop app (`crates/fig_desktop` + `packages/dashboard-app`) was cleaned in
`chore(desktop): strip Amazon branding and leftovers of removed features`. Still open:

- [x] **AWS telemetry removed.** The `fig_telemetry`, `fig_telemetry_core`, `fig_aws_common`,
      `amzn-toolkit-telemetry-client` and `aws-toolkit-telemetry-definitions` crates are gone, along
      with the hidden `telemetry` subcommand and the dashboard toggle. The desktop API and figterm
      still accept the telemetry requests and drop them, for wire compatibility.
- [ ] **Unused telemetry bindings:** `packages/api-bindings` still exports `Telemetry`
      (`telemetry.ts`, `sendTelemetry*Request`), and the protos keep `TelemetryTrackRequest`,
      `TelemetryPageRequest` and figterm's `TelemetryRequest`. Drop them with the api-bindings rename.
- [ ] **Rename the `@aws/amazon-q-developer-cli-api-bindings` npm package** (`packages/api-bindings`)
      and its ~70 importers (autocomplete, autocomplete-app, autocomplete-parser,
      api-bindings-wrappers, dashboard-app, tests/fig-api). Also rename the `@amzn/*` workspace
      package scopes (e.g. `@amzn/dashboard-app`, `@amzn/types`).
- [ ] **CLI (`q_cli`) still opens the AWS uninstall survey:** `fig_install::UNINSTALL_URL`
      (`https://pulse.aws/...`), used in `cli/uninstall.rs`, `cli/app/mod.rs`,
      `cli/internal/mod.rs`. Remove it or replace it.
- [ ] **AWS docs links in `fig_util::consts::url`** (`AUTOCOMPLETE_WIKI`, `AUTOCOMPLETE_SSH_WIKI`, …),
      e.g. used by `precog doctor`'s sshd_config check.
- [ ] **`CHAT_BINARY_NAME`** is still in `fig_util` and `fig_log` (`q chat` was removed).
- [ ] **`OnboardingAction::PostLogin`** in `proto/fig.proto` is a no-op left over from the auth
      removal. Drop it from the proto + handlers.
- [ ] **GNOME extensions** (`extensions/gnome-extension`, `extensions/gnome-legacy-extension`):
      `amazon-q-for-cli-*` schema/resource names, UUIDs, README.
- [ ] **VS Code / JetBrains extensions** (`extensions/vscode`, `extensions/jetbrains`): Amazon
      naming in the manifests and README.
- [ ] **Repo docs:** `SECURITY.md`, `turbo.json`, and the `packages/*/package.json` `repository`
      fields still point at `aws/amazon-q-developer-cli`.
- [ ] **Licensing:** `packages/dashboard-app/public/license/NOTICE.txt` and the root `NOTICE`
      keep the Amazon attribution. That is required for the Apache-2.0 upstream, so keep the
      attribution, but check the wording.
- [x] **CI `Deny` job was red on `main`.** cargo-deny now runs on the runner (pinned 0.20.2), not in
      the action's container. Dependency bumps and dropping the orphan `semantic_search_client` crate
      fixed most advisories. The rest are FIXME ignores in `deny.toml`, tracked below.
- [x] **Rustfmt drift:** the Fmt job, the pre-commit hook and `pnpm format` are pinned to
      `nightly-2026-06-20`. Bump all three together, and reformat when you do.
- [x] **Toolchain / SQLite bump:** Rust 1.97, rusqlite 0.43 + r2d2_sqlite 0.38 (fixes RUSTSEC-2026-0459),
      and a full `cargo update`. Not yet taken: semver-major bumps (gtk 0.19, notify 9, parking_lot 0.13,
      zbus 6 / zbus_xml 6); take them one at a time.
- [ ] **Windows CI dropped.** The Clippy/Test Windows jobs could never pass: `fig_ipc` uses
      `tokio::net::UnixStream` and fails with `compile_error!("Unsupported platform")`. Bring them back
      after a named-pipe (or `uds_windows`) IPC port.
- [ ] **`deny.toml` ignores to clear:**
  - chrono (via nu-protocol) and pin-utils (via nix): unmaintained, not vulnerable.
  - quick-xml 0.30 (dev-dep of vendored `crates/zbus` 4.4) and the unmaintained zvariant family:
    move `crates/dbus` to upstream zbus 5 and drop the vendored copy.
  - unsafe-libyaml and proc-macro-error2 via figterm's `alacritty_terminal` (serde_yaml, nu-protocol).
- [ ] **TLS provider:** rustls 0.23.48 deprecated the `ring` provider. `fig_request` keeps it under
      `#[allow(deprecated)]`. Move to `aws-lc-rs` (default provider, post-quantum key exchange).
- [ ] **Packaging scripts are still Amazon Q-branded** (`build-scripts/const.py`, `manifest.py`):
      `APP_NAME = "Amazon Q"`, `MACOS_BUNDLE_ID = "com.amazon.codewhisperer"`, binaries `q`/`qterm`/`q-desktop`,
      `LINUX_PACKAGE_NAME = "amazon-q"`, `com.amazon.*` signing identifiers, `"packaged_by": "amazon"`.
      `bundle/linux/install.sh` also still installs `q`/`qterm`, so packaged builds don't match the
      `precog` name the dashboard/help text uses.
      Align them with `fig_util::consts` (Precog / `dev.precog.cli` / `precog` / `precogterm`). The S3/CodeSigning
      upload steps in `build.py` are AWS-internal too. (The chat-binary download was already removed in PR #9.)
- [ ] **`crates/fig_desktop/Makefile` `install-macos-bundle`** installs the binary as `fig_desktop`, but the
      launch agent expects `APP_PROCESS_NAME` (`q_desktop`). It also writes no Info.plist. Fix the target or
      drop it (`ops-scripts/reinstall.sh` is the real path). This was there before the PR #9 review.
- [x] **Dashboard "View licenses"** now opens the in-app `/licenses` page, which reads the bundled
      `license/NOTICE.txt`. It works on every platform and install location (PR #9).
- [ ] **Leftover chat binaries from older installs:** macOS removes a `~/.local/bin/precogchat` symlink
      into an app bundle. On Linux the AppImage-extracted `precogchat` stays until `precog uninstall`,
      because deleting it blindly could remove a user's own file. Decide whether to add a guarded
      migration. Leave the upstream `qchat` name alone: it may belong to a real Amazon Q install.
- [ ] **`precog uninstall` deletes `~/.local/bin/precogchat` unconditionally** (`fig_install/src/common.rs`
      `all_binary_names`). We no longer ship it, so add an ownership check or drop it from the list.
- [ ] **`build-scripts` ruff lint** fails under current ruff (12 pre-existing errors: import sorting, UP035…).
      Pin ruff or run `ruff check --fix`.
- [ ] Smoke-test the dashboard on macOS after these changes (onboarding modal wordmark,
      Preferences, Help page).
