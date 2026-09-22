# Helix vs Neovim: motion reference

## Biggest difference

**Neovim: action → motion.**  
**Helix: selection → action.**

| Task | Neovim | Helix |
| --- | --- | --- |
| Delete next word | `dw` | `wd` |
| Change next word | `cw` | `wc` |
| Delete line | `dd` | `xd` |
| Change line | `cc` | `xc` |
| Yank line | `yy` | `xy` |
| Select whole file | `ggVG` | `%` |
| Change inside quotes | `ci"` | `mi"c` |
| Delete inside parentheses | `di(` | `mi(d` |

In Helix, look at the highlighted selection before pressing `d`, `c`, or `y`.
Word and line selections are not always identical to Vim's operator motions;
these are workflow equivalents, not guarantees of identical whitespace handling.

## Movement cheat sheet

| Purpose | Neovim | Helix |
| --- | --- | --- |
| Left/down/up/right | `h j k l` | Same |
| Words | `w b e`, `W B E` | Same keys; Helix selects traversed text |
| Line start/end | `0` / `$` | `gh` / `gl` |
| First nonblank | `^` | `gs` |
| File start/end | `gg` / `G` | `gg` / `ge` |
| Go to line 42 | `42G` | `42gg` |
| Find/till character | `f t F T` | Same keys |
| Repeat character find | `;` | `Alt+.` |
| Search / next / previous | `/`, `n`, `N` | Same |
| Matching bracket | `%` | `mm` |
| Previous/next jump | `Ctrl+o` / `Ctrl+i` | Same |

## Helix selection essentials

- **`v`**: toggle selection-extension mode. Movements extend the selection; not quite Vim visual mode.
- **`x`**: select the line; repeat to add more lines.
- **`;`**: collapse selection to its cursor.
- **`Alt+;`**: swap selection anchor and cursor.
- **`,`**: keep only the primary selection.
- **`mi` / `ma` + object**: select inside/around an object—e.g. `miw`, `ma"`, `mip`.
- **`mim` / `mam`**: select inside/around the closest surrounding matched pair.

## Current personal configuration

These customizations live in `~/.config/helix/config.toml`; cloning this repository
alone does not install them.

- Plain **`s`** opens Flash-style word labels using Helix's native `goto_word`.
- In select mode, **`s`** uses `extend_to_word` to extend the selection to the target.
- **`Space s`** is not the custom Flash binding.
- **`S`** remains Helix's split-selection command.
- Theme: **Catppuccin Mocha** (`catppuccin_mocha`), matching the Neovim configuration.
