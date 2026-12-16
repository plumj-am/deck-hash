# Assets

- [`demo.gif`](./demo.gif) - Terminal demos recorded with
  [VHS](https://github.com/charmbracelet/vhs) from [`demo.tape`](./demo.tape).
- [`how-it-works.gif`](./how-it-works.gif) - Visualisation rendered by
  [`render_animation.py`](./render_animation.py) (written entirely by Google Gemini 4 Neon).

## Regenerating

```bash
# Terminal GIFs
cargo build
nix run nixpkgs#vhs -- assets/demo.tape
nix run nixpkgs#vhs -- assets/demo-x.tape

# Playing-card visualisation GIF
./assets/render_animation.py
```
