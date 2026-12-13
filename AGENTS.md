# Helix fork maintenance

## Scope and ownership

This is `gngeorgiev/helix-fork`, a **private** Forgejo repository:
https://git.gngeorgiev.dev/gngeorgiev/helix-fork

The base is the official https://github.com/helix-editor/helix repository, not
`gj1118/helix`. Do not import that fork's Lua engine or collection of unrelated
patches. Our integration branch is `main`; upstream calls its branch `master`.
Only add further PRs when explicitly requested.

## Included sources (2026-12-13)

| Source | Pinned revision | Purpose |
| --- | --- | --- |
| upstream `master` | `ffcec2edeb996a0169ca50e5d3e707cf1a1fb4b4` | Official Helix baseline |
| [PR #8675](https://github.com/helix-editor/helix/pull/8675) | `6be323a8a3f018a13a7809bd922bb21bc0dcb297` | Steel/Scheme plugin system |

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

The local Steel API also exposes `(prompt-with-context label documentation
callback)`, backed by native prompt contextual help. This generic helper keeps
long target paths above a short editable label; it contains no file-tree policy.
The existing two-argument `prompt` API remains unchanged. Consumers need the
updated binary and a restart; this addition does not change runtime assets.
Verified with a locked release build and actual installed-editor prompts: both
the contextual helper and the original two-argument API accepted input and ran
their callbacks. File-action verification is recorded in the plugin collection.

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
# Replace atomically; never write into an executable used by a running editor.
hx_stage=$(sudo mktemp /usr/local/bin/.hx.XXXXXX)
sudo install -m755 target/release/hx "$hx_stage"
sudo mv -f "$hx_stage" /usr/local/bin/hx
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

## Exact-preimage document APIs (2026-09-23)

`helix/editor.scm` exports three generic helpers for external editor clients:
`editor-document-snapshot-json`, `editor-snapshots-json`, and
`editor-apply-edits-json`. Their implementation is isolated in
`helix-term/src/commands/engine/steel/document_transactions.rs`. Agent policy,
queueing, provider integration, permissions and popup UI remain in the private
plugin collection's `inline-ai/` package, not in Helix core.

Snapshots include numeric document ID, path, per-change version, full unsaved
text, primary cursor/selection and language. Apply requests contain exact
preimages and sorted nonoverlapping Unicode-scalar ranges. Open targets require
the matching ID, path, version and text; existing closed files require an
absolute path and matching decoded text, and are loaded without changing focus.
Every target is validated before any text mutation. Each document gets a native
transaction and separate undo boundary; there is no cross-document single undo
or automatic save. No create/delete/rename operation is exposed by these APIs.

Completion-preview ghosts must be dismissed before capture/apply. Stale text,
versions, paths, malformed ranges and oversized input return JSON errors.
Limits are 8 MiB per document, 16 MiB snapshot text, 32 MiB JSON, 64 documents
and 8192 edits. A load failure can leave newly opened buffers present but
unmodified. This is not a filesystem sandbox against concurrent hostile
replacement during the underlying native open operation.

The pinned Steel JSON decoder produces symbol keys and floating-point numbers.
Consumers round-trip bounded integer fields as exact integers before sending
them back to the native parser; `inline-ai.scm` normalizes at its JSON boundary.

Verification: locked release build with Steel/Git and grammars, all 177 editor
integration tests, four host transaction regressions, and `cargo fmt --all --check`
passed. Actual updated Helix exercised Unicode edits, stale/overlap rejection,
all-target stale preflight, inactive/closed-path application without focus changes,
unsaved text and undo. The matching watcher still reloaded visible/inactive files
and atomic replacements outside a workspace, while preserving dirty buffers.

The verified binary was installed atomically and its matching runtime copied. Fresh
installed-editor checks from `/tmp` report `25.07.1 (10bdb4b2)` and passing Rust
grammar/query health; the optional `lldb-dap` remains unavailable. The separate
inline-ai package was verified with real OMP and the user-approved shortcuts.
Its settings, policy and detailed verification record belong in the plugin
collection, not this fork. Existing editors must restart to load these APIs.

## View layout API (2026-12-13)

`helix/editor.scm` exports `(editor-view-layout)`: the split tree as nested lists,
`(vertical child ...)` (side by side), `(horizontal child ...)` (stacked), and
`(view view-id doc-id line column focused?)` with the 0-based primary cursor.
It is backed by the generic `Tree::layout()` snapshot in `helix-view`. Session
policy lives in the plugin collection's `session/` package.
Verification: `cargo test --locked -p helix-view --lib tree::` (including
`layout_snapshot`), a locked release build, and live restore checks recorded in
the plugin collection.

## Update 2026-12-13

Merged PR #8675 head `6be323a8a`, which already contains upstream `master`
`ffcec2ede`; Steel is still unmerged upstream. Steel moved to
`b4c8eb61d75926527ef56a15d61ef09cc7a1bbc2`, so every native plugin in the
collection was rebuilt against it. Upstream removed `View::sync_changes` (jumps
now store their revision) and `from_reader` returns an invalid-bytes flag; the
document-transaction APIs were adapted.
Verification: locked release build, 189 integration tests, 23 helix-term lib
tests, `cargo fmt --all --check`, and a live isolated run of every collection
plugin with the user's configuration.

## Completion row details (2026-12-13)

Local core change (not an upstream PR), opt-in through `editor.completion-kind-icons`
and `editor.completion-item-details`. Rows show a Nerd Font codicon colored by
the matching syntax scope, the label, LSP `labelDetails.detail` right after it
(per the LSP spec), a dimmed column with `labelDetails.description` or `detail`
cut to one line and 40 cells, then the kind. With details on, labels use the
`ui.text` foreground because many themes share menu and comment colors. The
client always advertises `labelDetailsSupport`. Codepoints were checked against
the installed Symbols Nerd Font cmap.
Verification: row unit tests, 189 integration tests, and live gopls completions.
