# Assets

The demo GIF (`demo.gif`) is recorded with [VHS](https://github.com/charmbracelet/vhs) from
[`demo.tape`](./demo.tape).

```bash
# 1. Build the binary
cargo build

# 2. Record the GIF
nix run nixpkgs#vhs -- assets/demo.tape
```
