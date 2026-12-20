# Bundled fonts

Official font releases bundled for the Impulse "hud" restyle
(see `UI_IMPULSE.md` §1.2 and §5 decision 3). Both faces are licensed under
the **SIL Open Font License 1.1** — see `OFL-ChakraPetch.txt` and
`OFL-JetBrainsMono.txt`. Downloads were taken from the official upstream
sources (Google Fonts / JetBrains), **not** from the GPL-3.0 `ref/impulse/`
reference project.

| File | Face | Weight | Used by |
|---|---|---|---|
| `ChakraPetch-Regular.ttf` | Chakra Petch | 400 | UI body text |
| `ChakraPetch-SemiBold.ttf` | Chakra Petch | 600 | row names |
| `ChakraPetch-Bold.ttf` | Chakra Petch | 700 | tracked uppercase display roles |
| `JetBrainsMono-Regular.ttf` | JetBrains Mono | 400 | hints, monospace fallback |
| `JetBrainsMono-Medium.ttf` | JetBrains Mono | 500 | eyebrows, meta, code, fields |
| `JetBrainsMono-Bold.ttf` | JetBrains Mono | 700 | tags, big figures |

Only the weights the role scale uses are embedded (`src/fonts.rs`). The full
upstream downloads live in the gitignored `fonts/` folder for reference; the
bundled subset here is what ships. Exo 2 (the reference's Cyrillic fallback)
is intentionally not bundled — the GUI is Latin-only.