# Helix fork maintenance

## Scope and ownership

This is `gngeorgiev/helix-fork`, a **private** Forgejo repository:
https://git.gngeorgiev.dev/gngeorgiev/helix-fork

The base is the official https://github.com/helix-editor/helix repository, not
`gj1118/helix`. Do not import that fork's Lua engine or collection of unrelated
patches. Our integration branch is `main`; upstream calls its branch `master`.
Only add further PRs when explicitly requested.

## Included sources (2026-09-21)

| Source | Pinned revision | Purpose |
| --- | --- | --- |
| upstream `master` | `079a789e8cb08ead67f19e1971a1b7438b37354b` | Official Helix baseline |
| [PR #8675](https://github.com/helix-editor/helix/pull/8675) | `09d67dfe7300ab18c267e6b0cbfbb493cce21d37` | Steel/Scheme plugin system |

Steel is the only additional PR included in the current source tree. It remains
experimental/unmerged upstream; preserve its provenance and do not describe this
fork as an official release. There is no built-in automatic buffer reload.
PR #14544 and its borrowed-path adaptation were reverted without rewriting
history. The older polling PR #13963 is not included either.

All locally maintained plugins belong in the separate **private** collection
https://git.gngeorgiev.dev/gngeorgiev/helix-plugins, not in this fork. Its
`file-watcher/` package is derived from
https://github.com/mattwparas/helix-file-watcher at
`8cd0726da47be4a1011c3246ff308c1dfefda9d1` (MIT, Matthew Paras 2026). It contains
the Scheme package (`helix-file-watcher`) and native Rust extension. The
collection's root `AGENTS.md` records local safety changes and the build/install
procedure. The local checkout is
`/home/gngeorgiev/projects/helix-plugins`; future plugins also belong there.

The collection also owns the `ui` → `terminal` → `lazygit` composition:
reusable themed popup framing, a native PTY-backed terminal component, and the
thin Git application command. Keep these features out of Helix core. Follow
the collection's installer and real-TUI verification instructions; rebuilding
this fork alone does not install these packages.

## Remotes and history

- `origin`: `https://git.gngeorgiev.dev/gngeorgiev/helix-fork.git` (private, writable).
- `upstream`: `https://github.com/helix-editor/helix.git` (read-only source).
- `main`: merge-based integration branch; push only to `origin`.
- Initial source pins remain recorded as `fork/base-2026-09-21`,
  `fork/pr-8675-2026-09-21`, and `fork/pr-14544-2026-09-21` tags. The watcher tag
  and pre-cutover commits are historical provenance only, not the current
  supported feature set. Do not move or delete them.

Never push all local branches/tags or mirror a clone. Never force-push `main`.
Do not commit credentials, local editor configuration, build outputs, grammar
source checkouts, or generated user Steel modules.

## Updating upstream and PRs

Start with a clean working tree. Create an update branch from `main`, then:

```sh
git fetch upstream master
git fetch upstream +refs/pull/8675/head:refs/remotes/upstream/pr-8675
git switch -c update/helix-YYYY-MM-DD main
git merge --no-ff upstream/master
```

Check the Steel PR's current status before integrating it. If upstream has merged a
feature, avoid reintroducing the old PR version. If a PR head is a descendant of
the recorded pin, merge it with `git merge --no-ff upstream/pr-NUMBER`. If its
author rebased/force-pushed, compare the old and new series with `git range-diff`
and port only the needed changes; do not blindly merge divergent histories.
Update the table above and add new dated source-pin tags after verification.
Retain existing dated tags.

Resolve conflicts semantically, not with blanket `ours`/`theirs`:

- Preserve upstream workspace-trust checks, including `trust_full` on document
  reload and VCS APIs.
- Preserve Steel configuration, command dispatch, and editor state.
- Preserve current upstream LSP create/delete/rename semantics and options.
- Keep the compatible Steel Git revision in `Cargo.lock`. Reconcile the lockfile
  with `cargo fetch` only when manifests change; normal builds use `--locked`.
- The initial Steel integration uses the Steel PR lockfile plus upstream-required
  gix updates. Do not update every dependency unnecessarily.
- Retain the duplicate terminal-event import fix in the integration test helpers.
- Do not reintroduce #14544, `filesentry`, or a built-in auto-reload handler.
  Watcher behavior belongs in the separate plugin collection.

Run the checks below, commit any integration fixes, merge the verified update
branch into `main`, and push `main` and only the newly created source-pin tags.
Do not auto-install an unverified update over the working editor.

## Build and system-wide install

Requires Rust >= 1.90, Git, a C/C++ compiler, and network access for locked Cargo
sources and tree-sitter grammars. Steel and Git are enabled by default, but use
explicit features for clarity. Build as the normal user, never as root:

```sh
HELIX_DEFAULT_RUNTIME=/usr/local/share/helix/runtime \
  cargo build --release --locked -p helix-term --features steel,git
```

The build script fetches/builds grammars into `runtime/grammars`. Do not set
`HELIX_DISABLE_AUTO_GRAMMAR_BUILD` for a complete installation. Install the
binary and matching runtime together:

```sh
sudo install -Dm755 target/release/hx /usr/local/bin/hx
sudo install -d /usr/local/share/helix/runtime
# Copy runtime files without the large grammar source/build checkout.
tar -C runtime --exclude='./grammars/sources' -cf - . \
  | sudo tar -C /usr/local/share/helix/runtime -xf -
sudo install -Dm644 contrib/completion/hx.bash /usr/local/share/bash-completion/completions/hx
sudo install -Dm644 contrib/completion/hx.fish /usr/local/share/fish/vendor_completions.d/hx.fish
sudo install -Dm644 contrib/completion/hx.zsh /usr/local/share/zsh/site-functions/_hx
hx --version
hx --health rust
```

Runtime is copied, not linked to this checkout. `/usr/local/bin/hx` must work
from outside the repository. User runtime directories or `HELIX_RUNTIME` can
override the compiled-in fallback; check `hx --health` when diagnosing mismatches.
Do not overwrite existing user configuration.

## Steel configuration

Steel plugins run inside `hx`; the standalone `steel`, `forge`, and Steel LSP
executables are optional separate tools, not required to run embedded plugins.
See `STEEL.md` and `helix-term/src/commands/engine/steel/` for the API.

User commands go in `~/.config/helix/helix.scm`; startup code goes in `init.scm`.
A minimal plugin smoke test exports a command that inserts a known string:

```scheme
(require (prefix-in helix. "helix/static.scm"))
(provide fork-plugin-smoke)
(define (fork-plugin-smoke)
  (helix.insert_string "STEEL_PLUGIN_OK"))
```

Use an isolated temporary configuration for smoke tests, not the user's actual
configuration. Invoke the exported command through `:fork-plugin-smoke` and
verify the inserted text. Adapt the example if the PR's command API changes.

## Plugin reload behavior and verification

Automatic reload requires the separately installed `file-watcher/` plugin from
`gngeorgiev/helix-plugins`. Building or installing this fork alone does not
install or enable it. Follow the plugin collection's `AGENTS.md` for its native
extension build, package installation, startup configuration, and safety policy.
Use matching Steel/native-extension versions; a successful editor build is not
proof that a native plugin loads.

The removed PR's `[editor.auto-reload]`, `[editor.auto-reload.poll]`, and
`[editor.file-watcher]` configuration tables are no longer supported. Remove
those tables from configurations that previously enabled the built-in watcher;
do not replace or overwrite unrelated user configuration. Do not assume the
plugin has the old PR's prompt, workspace watching, or polling behavior.

Before installing or publishing an update:

1. Build the release binary with Steel and the locked dependencies.
2. Run applicable existing integration tests:
   `cargo test --locked -p helix-term --features integration,steel,git --test integration`.
3. Launch the actual TUI in a dedicated tmux session and isolated temporary
   config. Exercise a Steel command; capture the rendered state or written result.
4. Install and enable the collection's file-watcher package in that isolated
   configuration. Modify a temporary file externally and verify the visible
   buffer reloads; also exercise an inactive open buffer.
5. Make an unsaved edit, then modify the file externally. Verify the unsaved text
   remains intact; follow the plugin's documented conflict handling, not the
   removed built-in watcher's prompt contract.
6. Verify the plugin's documented behavior outside a workspace and after atomic
   file replacement. Consult its own verification record for exact coverage.
7. After installation, run `/usr/local/bin/hx --version` and `hx --health rust`
   outside this checkout; confirm runtime and grammars resolve.
8. Remove only the temporary test files/sessions created for this verification.

Document any upstream PR or plugin limitations and failing checks honestly. Do
not hide failures by disabling Steel, workspace trust, or grammars. Record plugin
verification in the plugin collection; verify editor and plugin together before
claiming automatic reload works.

## Historical initial verification (2026-09-21, before watcher removal)

These results describe the old source tree containing #14544. They are
superseded for the current cutover and are **not evidence for the separate
file-watcher plugin** or for a build of the current tree.

- Release build with `steel,git` succeeded, including grammar compilation.
- Existing `helix-term` integration suite: 177 passed.
- `cargo fmt --all --check` passed.
- Actual tmux TUI: exported Steel command inserted and saved `STEEL_PLUGIN_OK`.
- External edits reloaded both the visible buffer and an inactive open buffer.
- A file outside the workspace reloaded via polling.
- An external edit to an unsaved buffer displayed a reload prompt; Escape kept
  the unsaved text intact.
- Historical integration fixes retained trust-aware VCS discovery/reload and
  adapted the watcher's old `Option<&PathBuf>` assumptions to upstream
  `Option<&Path>`. The watcher-specific adaptation was reverted with #14544.
- The duplicate terminal-event import fix in the existing test helpers remains.

## Cutover verification status

The #14544 merge was reverted relative to its first parent, together with its
follow-up path adaptation. The resulting source baseline is the official
upstream + Steel merge, plus the retained integration-test import fix and this
maintenance document.

Fresh verification after cutover (2026-09-21): release build succeeded and all
177 editor integration tests passed. Installed `/usr/local/bin/hx` reports
`25.07.1 (8cde90f4)`; runtime and Rust grammar/query health checks pass from
`/tmp`. The optional `lldb-dap` debugger is not installed.

The separate plugin was built, installed under `~/.config/helix/helix-file-watcher`
with its native library under `~/.steel/native`, and enabled in `init.scm`.
Launching the installed `hx` from `/tmp` with the real user configuration
successfully reloaded an external edit. Detailed plugin safety and replacement
verification is recorded in the plugin collection's `AGENTS.md`.
