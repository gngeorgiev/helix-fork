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
| [PR #14544](https://github.com/helix-editor/helix/pull/14544) | `30993172445062d356810d3ab77d953f15c36ae4` | File watching and automatic buffer reload |

File reload is implemented in the editor by #14544, not as a separate Steel
plugin. The older polling PR #13963 was closed in favor of #14544 and is not
included. Both selected PRs are experimental/unmerged upstream; preserve their
provenance and do not describe this fork as an official release.

## Remotes and history

- `origin`: `https://git.gngeorgiev.dev/gngeorgiev/helix-fork.git` (private, writable).
- `upstream`: `https://github.com/helix-editor/helix.git` (read-only source).
- `main`: merge-based integration branch; push only to `origin`.
- Initial source pins are also recorded as `fork/base-2026-09-21`,
  `fork/pr-8675-2026-09-21`, and `fork/pr-14544-2026-09-21` tags.

Never push all local branches/tags or mirror a clone. Never force-push `main`.
Do not commit credentials, local editor configuration, build outputs, grammar
source checkouts, or generated user Steel modules.

## Updating upstream and PRs

Start with a clean working tree. Create an update branch from `main`, then:

```sh
git fetch upstream master
git fetch upstream +refs/pull/8675/head:refs/remotes/upstream/pr-8675 \
  +refs/pull/14544/head:refs/remotes/upstream/pr-14544
git switch -c update/helix-YYYY-MM-DD main
git merge --no-ff upstream/master
```

Check each PR's current status before integrating it. If upstream has merged a
feature, avoid reintroducing the old PR version. If a PR head is a descendant of
the recorded pin, merge it with `git merge --no-ff upstream/pr-NUMBER`. If its
author rebased/force-pushed, compare the old and new series with `git range-diff`
and port only the needed changes; do not blindly merge divergent histories.
Update the table above and add new dated source-pin tags after verification.
Retain existing dated tags.

Resolve conflicts semantically, not with blanket `ours`/`theirs`:

- Preserve upstream workspace-trust checks, including `trust_full` on document
  reload and VCS APIs. Watcher Git discovery must respect the trust decision.
- Preserve Steel configuration, command dispatch, and editor state while adding
  watcher fields and hooks.
- Preserve current upstream LSP create/delete/rename semantics and options;
  suppress duplicate LSP file notifications only when the watcher covers a path.
- Keep the compatible Steel Git revision in `Cargo.lock`. Reconcile the lockfile
  with `cargo fetch` only when manifests change; normal builds use `--locked`.
- The initial integration uses the Steel PR lockfile plus upstream-required gix
  updates, then adds filesentry. Do not update every dependency unnecessarily.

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

## Reload behavior and verification

#14544 enables automatic reload by default. Unmodified buffers reload; modified
buffers require a prompt before overwriting in-memory changes. Files outside
watched workspaces, hidden files, and ignored files use polling (default 5 s).
Relevant configuration:

```toml
[editor.auto-reload]
enable = true
prompt-if-modified = true

[editor.auto-reload.poll]
enable = true
interval = 5000

[editor.file-watcher]
enable = true
require-workspace = true
```

Before installing or publishing an update:

1. Build the release binary with Steel and the locked dependencies.
2. Run applicable existing integration tests:
   `cargo test --locked -p helix-term --features integration,steel,git --test integration`.
3. Launch the actual TUI in a dedicated tmux session and isolated temporary
   config. Exercise a Steel command; capture the rendered state or written result.
4. Open a file in a temporary workspace, modify it externally, and verify the
   buffer updates without user intervention. Also check an inactive open buffer.
5. Make an unsaved edit, then modify the file externally. Verify it is not
   silently overwritten; dismiss the reload prompt and confirm the edit remains.
6. Check a file outside the workspace to exercise the polling fallback.
7. After installation, run `/usr/local/bin/hx --version` and `hx --health rust`
   outside this checkout; confirm runtime and grammars resolve.
8. Remove only the temporary test files/sessions created for this verification.

Document any upstream PR limitations or failing checks honestly. Do not hide
failures by disabling Steel, reload, workspace trust, or grammars.

## Initial verification (2026-09-21)

- Release build with `steel,git` succeeded, including grammar compilation.
- Existing `helix-term` integration suite: 177 passed.
- `cargo fmt --all --check` passed.
- Actual tmux TUI: exported Steel command inserted and saved `STEEL_PLUGIN_OK`.
- External edits reloaded both the visible buffer and an inactive open buffer.
- A file outside the workspace reloaded via polling.
- An external edit to an unsaved buffer displayed a reload prompt; Escape kept
  the unsaved text intact.
- Integration fixes: retained trust-aware VCS discovery/reload, adapted the
  watcher's old `Option<&PathBuf>` assumptions to upstream `Option<&Path>`,
  and removed a duplicate terminal-event import in the existing test helpers.

The alternative https://github.com/mattwparas/helix-file-watcher was reviewed but
is not installed. Its current Scheme code reloads on newer timestamps without
an unsaved-buffer guard. Do not enable it alongside the built-in watcher.
