# gngeorgiev/helix-fork

Personal build of [Helix](https://github.com/helix-editor/helix) with the
[Steel plugin system](https://github.com/helix-editor/helix/pull/8675) merged in.
This is not an official Helix release. The upstream README follows below.

Plugins written for this fork live in
[gngeorgiev/helix-plugins](https://github.com/gngeorgiev/helix-plugins): file tree,
lazygit popup, terminal, sessions, file watcher, inline AI and more.

## What's different from upstream

| Change | Notes |
| --- | --- |
| Steel plugins | [PR #8675](https://github.com/helix-editor/helix/pull/8675), Scheme plugins and native Rust extensions. See [STEEL.md](STEEL.md) |
| `(prompt-with-context label documentation callback)` | Prompt with contextual help shown above a short editable label |
| `editor-document-snapshot-json`, `editor-snapshots-json`, `editor-apply-edits-json` | Read documents and apply edits that only land if the text still matches, with one undo step per document |
| `(editor-view-layout)` | Split tree snapshot with each view's document and cursor, used to restore sessions |
| Completion row details | Kind icons and type/signature column in the completion menu, off by default |

Turn on the completion details in `config.toml` (icons need a
[Nerd Font](https://www.nerdfonts.com/)):

```toml
[editor]
completion-kind-icons = true
completion-item-details = true
```

## Build and install

Needs Rust 1.90+, Git and a C/C++ compiler.

```sh
HELIX_DEFAULT_RUNTIME=/usr/local/share/helix/runtime \
  cargo build --release --locked -p helix-term --features steel,git
sudo install -m755 target/release/hx /usr/local/bin/hx
sudo install -d /usr/local/share/helix/runtime
tar -C runtime --exclude='./grammars/sources' -cf - . \
  | sudo tar -C /usr/local/share/helix/runtime -xf -
hx --health
```

Steel commands go in `~/.config/helix/helix.scm`, startup code in
`~/.config/helix/init.scm`.

---

<div align="center">

<h1>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="logo_dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="logo_light.svg">
  <img alt="Helix" height="128" src="logo_light.svg">
</picture>
</h1>

[![Build status](https://github.com/helix-editor/helix/actions/workflows/build.yml/badge.svg)](https://github.com/helix-editor/helix/actions)
[![GitHub Release](https://img.shields.io/github/v/release/helix-editor/helix)](https://github.com/helix-editor/helix/releases/latest)
[![Documentation](https://shields.io/badge/-documentation-452859)](https://docs.helix-editor.com/)
[![GitHub contributors](https://img.shields.io/github/contributors/helix-editor/helix)](https://github.com/helix-editor/helix/graphs/contributors)
[![Matrix Space](https://img.shields.io/matrix/helix-community:matrix.org)](https://matrix.to/#/#helix-community:matrix.org)

</div>

![Screenshot](./screenshot.png)

A [Kakoune](https://github.com/mawww/kakoune) / [Neovim](https://github.com/neovim/neovim) inspired editor, written in Rust.

The editing model is very heavily based on Kakoune; during development I found
myself agreeing with most of Kakoune's design decisions.

For more information, see the [website](https://helix-editor.com) or
[documentation](https://docs.helix-editor.com/).

All shortcuts/keymaps can be found [in the documentation on the website](https://docs.helix-editor.com/keymap.html).

[Troubleshooting](https://github.com/helix-editor/helix/wiki/Troubleshooting)

# Features

- Vim-like modal editing
- Multiple selections
- Built-in language server support
- Smart, incremental syntax highlighting and code editing via tree-sitter

Although it's primarily a terminal-based editor, I am interested in exploring
a custom renderer (similar to Emacs) using wgpu.

Note: Only certain languages have indentation definitions at the moment. Check
`runtime/queries/<lang>/` for `indents.scm`.

# Installation

[Installation documentation](https://docs.helix-editor.com/install.html).

[![Packaging status](https://repology.org/badge/vertical-allrepos/helix-editor.svg?exclude_unsupported=1)](https://repology.org/project/helix-editor/versions)

# Contributing

Contributing guidelines can be found [here](./docs/CONTRIBUTING.md).

# Getting help

Your question might already be answered on the [FAQ](https://github.com/helix-editor/helix/wiki/FAQ).

Discuss the project on the community [Matrix Space](https://matrix.to/#/#helix-community:matrix.org) (make sure to join `#helix-editor:matrix.org` if you're on a client that doesn't support Matrix Spaces yet).

# Credits

Thanks to [@jakenvac](https://github.com/jakenvac) for designing the logo!
