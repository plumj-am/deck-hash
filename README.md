# deck-hash

A silly hashing algorithm powered by a virtual deck of playing cards.

Since there are $52! \approx 8.07 \times 10^{67}$ ways to order a standard deck of cards, a single
shuffled deck naturally holds **~225.58 bits** of state (between SHA-1 and SHA-256). Add the two
Jokers ($54! \approx 237.38$ bits) or allow cards to flip face-up/face-down ($52! \times 2^{52}
\approx 277.58$ bits) and you can even produce a full 256-bit digest.

> **Disclaimer:** This is a fun, toy hashing algorithm. Do **not** use it for real cryptography,
> passwords, or security-critical applications.

![deck-hash demo](assets/demo.gif)

---

## How it works

1. Starts with a factory-sealed 52-card deck (or 54 cards with `--jokers`).
2. Each input byte mixes with the current top, middle, and bottom cards to drive physical card
   moves: cuts, overhand packet flips, Faro in/out-shuffles, card swaps, and (when enabled)
   Solitaire-style Joker triple-cuts.
3. Absorbs message length and config flags, then runs 7 self-driven dealer mixing rounds (pile
   deals, Mongean shuffles, and card-driven passes) for avalanche diffusion.
4. Encodes the final deck permutation bijectively via its Lehmer code (29 bytes for 52 cards, 30
   bytes for 54 cards), or folds the face-down orientation bits into an exact 32-byte (256-bit)
   digest with `--256`.

---

## Running & Building

### With Cargo

```bash
cargo run -- "hello world"
```

### With Nix

```bash
# Run directly
nix run -- "hello world"

# Build the CLI binary to ./result/bin/deck-hash
nix build

# Enter the dev shell
nix develop
```

---

## CLI Usage

By default, `deck-hash` prints **all** output formats (`--format all`):

```bash
deck-hash "hello world"
```

### Options

| Flag                    | Description                                                                       |
| ----------------------- | --------------------------------------------------------------------------------- |
| `-f, --format <FORMAT>` | Output format: `all` _(default)_, `hex`, `base64`, `icons`, `ascii`, or `unicode` |
| `-j, --jokers`          | Include Black and Red Jokers (54-card deck)                                       |
| `--256`                 | Enable 256-bit mode (cards flip face-up/face-down; exact 32-byte digest)          |
| `-r, --rounds <N>`      | Number of finalization mixing rounds _(default: `7`)_                             |
| `-i, --file <PATH>`     | Hash bytes from a file instead of an argument or stdin                            |
| `--avalanche`           | Run a 1-bit flip avalanche comparison against the input                           |
| `-h, --help`            | Print help                                                                        |
| `-V, --version`         | Print version                                                                     |

### Examples

```bash
# Default output (prints all 5 formats)
deck-hash "hello world"

# Single format: Unicode playing cards with Jokers
deck-hash --format unicode --jokers "ace of spades"

# 256-bit mode with 1-bit avalanche stats
deck-hash --256 --avalanche "hello world"

# Hash from stdin
printf "shuffle me" | deck-hash --format icons

# Hash a file
deck-hash --file Cargo.toml --format hex
```

### Format notes

- **`icons`**: Suit symbols (`A♠ 10♥ K♦ 🃏B 🃏R`). In `--256` mode, face-down cards append `↓`.
- **`ascii`**: Pure ASCII (`AS 10H KD JB JR`). In `--256` mode, face-down cards use a lowercase
  suit/joker (`As`, `jb`).
- **`unicode`**: Unicode Playing Card glyphs (`🂡 🂺 🃎 🃏 🂿`). In `--256` mode, face-down cards
  append `↓`.

---

## Library

```rust
use deck_hash::{DeckConfig, DeckHasher};

let config = DeckConfig {
    jokers: true,
    mode_256: true,
    final_rounds: 7,
};

let digest = DeckHasher::hash(b"hello world", config);
println!("hex:   {}", digest.to_hex());
println!("cards: {}", digest.to_icons());
```

## Contributing

This is a silly project but feel free to open a PR/issue if something is wrong or can be improved.

## License

```
The MIT License (MIT)

Copyright (c) 2026-present plumjam <git@plumj.am>

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```
