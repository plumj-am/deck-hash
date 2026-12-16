#!/usr/bin/env nix
#! nix shell --impure --expr ``let pkgs = import <nixpkgs> {}; in [ (pkgs.python3.withPackages (ps: [ ps.pillow ])) pkgs.ffmpeg ]`` --command python3
"""
Render a visual playing-card animation GIF explaining how deck-hash works.

NOTE: This file was created entirely by Google Gemini 4 Neon
"""

from __future__ import annotations

import math
import os
import subprocess
import tempfile
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

# ---------------------------------------------------------------------------
# Configuration
# ---------------------------------------------------------------------------
W, H = 1280, 720
FPS = 24
OUT_GIF = Path("assets/how-it-works.gif")
INPUT_TEXT = "hello world"
EXPECTED_HEX = "00f692ec34ad18ea0a1adb7bed32f5e954858c5c8c6011d317f8547b36"

# Palette (Casino felt + Gruvbox dark)
BG_OUTER = (17, 24, 20)
BG_INNER = (28, 43, 35)
TABLE_BORDER = (44, 64, 52)
PANEL_BG = (26, 30, 28, 225)
PANEL_BORDER = (68, 76, 68)

CREAM = (251, 241, 199)
MUTED = (168, 153, 132)
DIM = (102, 92, 84)
GOLD = (250, 189, 47)
GREEN = (184, 187, 38)
AQUA = (142, 192, 124)
ORANGE = (254, 128, 25)
RED_SUIT = (204, 36, 29)
BLACK_SUIT = (29, 32, 33)
CARD_BG = (251, 245, 224)
CARD_BORDER = (196, 182, 150)

CARD_W, CARD_H = 74, 108
RIBBON_X0 = 42
RIBBON_STEP = 22.0  # 51 * 22.0 + 74 = 1196 -> centred in 1280
RIBBON_Y = 296


# ---------------------------------------------------------------------------
# Font discovery
# ---------------------------------------------------------------------------
def find_font(pattern: str) -> str:
    out = subprocess.check_output(
        ["fc-match", "-f", "%{file}", pattern], text=True
    ).strip()
    return out


FONT_SANS_BOLD = find_font("Lexend:style=SemiBold")
FONT_MONO_BOLD = find_font("Maple Mono NF:style=Bold")
FONT_MONO_REG = find_font("Maple Mono NF:style=Regular")
FONT_SUIT = find_font("DejaVu Sans:style=Bold")

F_TITLE = ImageFont.truetype(FONT_SANS_BOLD, 28)
F_STEP = ImageFont.truetype(FONT_SANS_BOLD, 25)
F_SUB = ImageFont.truetype(FONT_SANS_BOLD, 17)
F_MONO_LG = ImageFont.truetype(FONT_MONO_BOLD, 20)
F_MONO_MD = ImageFont.truetype(FONT_MONO_BOLD, 18)
F_MONO_SM = ImageFont.truetype(FONT_MONO_REG, 16)


# ---------------------------------------------------------------------------
# Exact deck-hash algorithm (matching src/hasher.rs & src/encoding.rs)
# ---------------------------------------------------------------------------
SUITS = ["♠", "♥", "♣", "♦"]
RANKS = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"]


def lehmer_hex(deck: list[int]) -> str:
    n = len(deck)
    used = [False] * n
    acc = 0
    for i, cid in enumerate(deck):
        digit = sum(1 for u in used[:cid] if not u)
        used[cid] = True
        acc = acc * (n - i) + digit
    return acc.to_bytes(29, "big").hex()


def cut(deck: list[int], pos: int) -> list[int]:
    p = pos % len(deck)
    return deck[p:] + deck[:p]


def overhand_flip(deck: list[int], start: int, length: int) -> list[int]:
    n = len(deck)
    end = min(start + min(length, n), n)
    out = list(deck)
    out[start:end] = reversed(out[start:end])
    return out


def faro_shuffle(deck: list[int], in_shuffle: bool) -> list[int]:
    half = len(deck) // 2
    out = []
    for i in range(half):
        if in_shuffle:
            out.append(deck[half + i])
            out.append(deck[i])
        else:
            out.append(deck[i])
            out.append(deck[half + i])
    return out


def card_swap(deck: list[int], i: int, j: int) -> list[int]:
    out = list(deck)
    out[i], out[j] = out[j], out[i]
    return out


def pile_deal(deck: list[int], num_piles: int, reverse_order: bool) -> list[int]:
    n = len(deck)
    num_piles = max(num_piles, 2)
    out: list[int] = []
    for p_idx in range(num_piles):
        orig = (num_piles - 1 - p_idx) if reverse_order else p_idx
        pile = [deck[i] for i in range(orig, n, num_piles)]
        if p_idx % 2 == 1:
            pile.reverse()
        out.extend(pile)
    return out


def mongean_shuffle(deck: list[int]) -> list[int]:
    half = len(deck) // 2
    out = [0] * len(deck)
    for k in range(half):
        out[half - 1 - k] = deck[2 * k + 1]
        out[half + k] = deck[2 * k]
    return out


def absorb_byte_steps(deck: list[int], byte: int):
    n = len(deck)
    top, mid, bot = deck[0], deck[n // 2], deck[n - 1]
    bot_rot = ((bot << 3) | (bot >> 5)) & 0xFF
    m = ((((byte + top) & 0xFF) * 37 + mid) & 0xFF) ^ bot_rot

    cut_pos = m % n
    d1 = cut(deck, cut_pos)

    start = (byte + top) % n
    length = 2 + (m % 13)
    d2 = overhand_flip(d1, start, length)

    in_shuf = ((byte ^ m) & 1) == 1
    d3 = faro_shuffle(d2, in_shuf)

    i = (byte * 5 + mid) % n
    j = (m * 7 + bot + 1) % n
    d4 = card_swap(d3, i, j)

    return {
        "m": m,
        "cut_pos": cut_pos,
        "after_cut": d1,
        "flip_start": start,
        "flip_end": min(start + min(length, n), n),
        "after_flip": d2,
        "in_shuf": in_shuf,
        "after_faro": d3,
        "swap_i": i,
        "swap_j": j,
        "after_swap": d4,
    }


def absorb_byte_fast(deck: list[int], byte: int) -> list[int]:
    return absorb_byte_steps(deck, byte)["after_swap"]


def run_full_hash(data: bytes):
    """Run exact deck-hash and return intermediate states for animation."""
    deck = list(range(52))
    byte0 = absorb_byte_steps(deck, data[0])
    deck = byte0["after_swap"]

    rest_byte_decks = []
    for b in data[1:]:
        deck = absorb_byte_fast(deck, b)
        rest_byte_decks.append((b, list(deck)))

    # Trailer (length + rounds + flags)
    trailer = (
        len(data).to_bytes(8, "little")
        + (7).to_bytes(8, "little")
        + bytes([0])
    )
    for b in trailer:
        deck = absorb_byte_fast(deck, b)
    after_trailer = list(deck)

    # 7 dealer rounds
    dealer_rounds = []
    for r in range(7):
        for idx in range(52):
            c = deck[idx]
            salt = (((c * 29 + r * 17 + idx) & 0xFF) ^ 0x5A)
            deck = absorb_byte_fast(deck, salt)
        after_pass = list(deck)
        piles = 3 + ((deck[0] + r) % 5)
        deck = pile_deal(deck, piles, (r & 1) == 1)
        after_pile = list(deck)
        deck = mongean_shuffle(deck)
        after_mongean = list(deck)
        dealer_rounds.append(
            {
                "round": r,
                "after_pass": after_pass,
                "piles": piles,
                "reverse": (r & 1) == 1,
                "after_pile": after_pile,
                "after_mongean": after_mongean,
            }
        )

    final_hex = lehmer_hex(deck)
    assert final_hex == EXPECTED_HEX, f"Mismatch: {final_hex} != {EXPECTED_HEX}"
    return byte0, rest_byte_decks, after_trailer, dealer_rounds, deck, final_hex


# ---------------------------------------------------------------------------
# Pre-render supersampled playing card sprites & felt background
# ---------------------------------------------------------------------------
def build_background() -> Image.Image:
    img = Image.new("RGB", (W, H), BG_OUTER)
    px = img.load()
    cx, cy = W * 0.5, H * 0.48
    max_d = math.hypot(cx, cy)
    for y in range(H):
        dy = (y - cy) * 1.15
        for x in range(W):
            dx = x - cx
            t = min(1.0, math.hypot(dx, dy) / max_d)
            t = t * t
            r = int(BG_INNER[0] * (1 - t) + BG_OUTER[0] * t)
            g = int(BG_INNER[1] * (1 - t) + BG_OUTER[1] * t)
            b = int(BG_INNER[2] * (1 - t) + BG_OUTER[2] * t)
            px[x, y] = (r, g, b)

    draw = ImageDraw.Draw(img)
    # Subtle casino table border frame
    draw.rounded_rectangle(
        [16, 16, W - 16, H - 16], radius=18, outline=TABLE_BORDER, width=2
    )
    return img


def make_card_sprite(cid: int, highlight: bool = False) -> Image.Image:
    """Render a 2x supersampled playing card with shadow and crisp corner pip."""
    S = 2
    pad = 8 * S
    cw, ch = CARD_W * S, CARD_H * S
    img = Image.new("RGBA", (cw + pad * 2, ch + pad * 2), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    # Drop shadow
    sh_off = 3 * S
    draw.rounded_rectangle(
        [pad + sh_off, pad + sh_off, pad + cw + sh_off, pad + ch + sh_off],
        radius=7 * S,
        fill=(0, 0, 0, 95),
    )

    # Optional gold highlight halo
    if highlight:
        draw.rounded_rectangle(
            [pad - 3 * S, pad - 3 * S, pad + cw + 3 * S, pad + ch + 3 * S],
            radius=9 * S,
            fill=(250, 189, 47, 110),
        )

    # Card body
    outline_col = GOLD if highlight else CARD_BORDER
    outline_w = (3 if highlight else 1) * S
    draw.rounded_rectangle(
        [pad, pad, pad + cw, pad + ch],
        radius=7 * S,
        fill=CARD_BG,
        outline=outline_col,
        width=outline_w,
    )

    suit_idx = cid // 13
    rank_idx = cid % 13
    suit = SUITS[suit_idx]
    rank = RANKS[rank_idx]
    colour = RED_SUIT if suit_idx in (1, 3) else BLACK_SUIT

    f_rank = ImageFont.truetype(FONT_SANS_BOLD, (13 if rank == "10" else 16) * S)
    f_pip_sm = ImageFont.truetype(FONT_SUIT, 16 * S)
    f_pip_lg = ImageFont.truetype(FONT_SUIT, 36 * S)

    # Top-left corner rank & suit (always visible in ribbon!)
    rx = pad + (3 if rank == "10" else 5) * S
    draw.text((rx, pad + 5 * S), rank, font=f_rank, fill=colour)
    draw.text((pad + 4 * S, pad + 22 * S), suit, font=f_pip_sm, fill=colour)

    # Large centre suit emblem
    bbox = draw.textbbox((0, 0), suit, font=f_pip_lg)
    tw, th = bbox[2] - bbox[0], bbox[3] - bbox[1]
    draw.text(
        (pad + (cw - tw) // 2 + 4 * S, pad + (ch - th) // 2 + 2 * S),
        suit,
        font=f_pip_lg,
        fill=colour,
    )

    return img.resize((CARD_W + 16, CARD_H + 16), Image.Resampling.LANCZOS)


# ---------------------------------------------------------------------------
# Easing & drawing helpers
# ---------------------------------------------------------------------------
def ease(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


def ribbon_pos(slot: int) -> tuple[float, float]:
    return (RIBBON_X0 + slot * RIBBON_STEP, float(RIBBON_Y))


class Renderer:
    def __init__(self, tmpdir: Path):
        self.tmpdir = tmpdir
        self.frame_idx = 0
        self.bg = build_background()
        self.sprites = [make_card_sprite(i, False) for i in range(52)]
        self.sprites_hi = [make_card_sprite(i, True) for i in range(52)]

    def draw_chrome(
        self,
        img: Image.Image,
        active_byte: int | None,
        done_bytes: int,
        phase_badge: str,
        step_title: str,
        step_sub: str,
        hex_str: str,
        final_glow: bool = False,
    ):
        draw = ImageDraw.Draw(img, "RGBA")

        # Title on top-left
        draw.text((42, 34), "deck-hash", font=F_TITLE, fill=CREAM)
        draw.text((196, 39), '"hello world"', font=F_MONO_LG, fill=GOLD)

        # Input byte pills
        px = 392
        py = 36
        for idx, ch in enumerate(INPUT_TEXT):
            label = "·" if ch == " " else ch
            if active_byte == idx:
                bg = GOLD
                fg = BLACK_SUIT
            elif idx < done_bytes:
                bg = (68, 86, 48)
                fg = CREAM
            else:
                bg = (36, 44, 40)
                fg = MUTED
            draw.rounded_rectangle([px, py, px + 30, py + 32], radius=7, fill=bg)
            bbox = draw.textbbox((0, 0), label, font=F_MONO_SM)
            tw = bbox[2] - bbox[0]
            draw.text((px + (30 - tw) // 2, py + 6), label, font=F_MONO_SM, fill=fg)
            px += 34

        # Phase badge on top-right
        bbox = draw.textbbox((0, 0), phase_badge, font=F_SUB)
        bw = bbox[2] - bbox[0] + 28
        bx = W - 42 - bw
        draw.rounded_rectangle(
            [bx, 36, bx + bw, 68],
            radius=9,
            fill=(38, 52, 44),
            outline=GREEN if final_glow else TABLE_BORDER,
            width=2 if final_glow else 1,
        )
        draw.text((bx + 14, 41), phase_badge, font=F_SUB, fill=GREEN if final_glow else AQUA)

        # Bottom panel
        draw.rounded_rectangle(
            [42, 548, W - 42, H - 32],
            radius=16,
            fill=PANEL_BG,
            outline=GOLD if final_glow else PANEL_BORDER,
            width=2 if final_glow else 1,
        )
        draw.text((66, 564), step_title, font=F_STEP, fill=GOLD if final_glow else CREAM)
        draw.text((66, 598), step_sub, font=F_SUB, fill=MUTED)

        # Live Lehmer-code hex digest bar
        draw.text((66, 638), "digest:", font=F_MONO_MD, fill=AQUA if final_glow else MUTED)
        draw.text(
            (156, 638),
            hex_str,
            font=F_MONO_MD,
            fill=GREEN if final_glow else CREAM,
        )

    def render_frame(
        self,
        cards_xy: list[tuple[int, float, float, bool]],
        active_byte: int | None,
        done_bytes: int,
        phase_badge: str,
        step_title: str,
        step_sub: str,
        hex_str: str,
        final_glow: bool = False,
    ):
        img = self.bg.copy()
        self.draw_chrome(
            img,
            active_byte,
            done_bytes,
            phase_badge,
            step_title,
            step_sub,
            hex_str,
            final_glow=final_glow,
        )
        for cid, x, y, hi in cards_xy:
            spr = self.sprites_hi[cid] if hi else self.sprites[cid]
            img.paste(spr, (int(round(x)) - 8, int(round(y)) - 8), spr)

        path = self.tmpdir / f"frame_{self.frame_idx:04d}.png"
        img.save(path)
        self.frame_idx += 1

    def hold_deck(self, deck: list[int], frames: int, **chrome):
        cards = [(cid, *ribbon_pos(i), False) for i, cid in enumerate(deck)]
        for _ in range(frames):
            self.render_frame(cards, **chrome)


# ---------------------------------------------------------------------------
# Animation choreography
# ---------------------------------------------------------------------------
def render_all():
    data = INPUT_TEXT.encode("utf-8")
    byte0, rest_bytes, after_trailer, dealer_rounds, final_deck, final_hex = (
        run_full_hash(data)
    )

    with tempfile.TemporaryDirectory() as td:
        r = Renderer(Path(td))
        deck0 = list(range(52))

        # 1. Factory-sealed deck (~1.9s)
        r.hold_deck(
            deck0,
            frames=45,
            active_byte=None,
            done_bytes=0,
            phase_badge="52! ≈ 225.6 bits",
            step_title="Factory-Sealed 52-Card Deck",
            step_sub="Every input byte drives physical card moves across all 52! permutations",
            hex_str=lehmer_hex(deck0),
        )

        # 2. Byte 0 ('h', 0x68) — Move 1: Cut
        cut_pos = byte0["cut_pos"]
        hex_cut = lehmer_hex(byte0["after_cut"])
        for f in range(40):
            t = ease(f / 39)
            lift = math.sin(t * math.pi)
            cards = []
            # Right half slides left first (drawn underneath)
            for slot in range(cut_pos, 52):
                cid = deck0[slot]
                x0, y0 = ribbon_pos(slot)
                x1, y1 = ribbon_pos(slot - cut_pos)
                cards.append((cid, x0 + (x1 - x0) * t, y0, False))
            # Left half lifts up and glides right (drawn on top)
            for slot in range(0, cut_pos):
                cid = deck0[slot]
                x0, y0 = ribbon_pos(slot)
                x1, y1 = ribbon_pos(52 - cut_pos + slot)
                cards.append((cid, x0 + (x1 - x0) * t, y0 - 96 * lift, True))
            r.render_frame(
                cards,
                active_byte=0,
                done_bytes=0,
                phase_badge="Byte 1/11 · 'h' (0x68)",
                step_title=f"1. Cut Deck at Position {cut_pos}",
                step_sub="Top packet lifts and moves to the bottom based on input byte + top/mid/bottom cards",
                hex_str=hex_cut if t > 0.65 else lehmer_hex(deck0),
            )
        r.hold_deck(
            byte0["after_cut"],
            frames=FPS,
            active_byte=0,
            done_bytes=0,
            phase_badge="Byte 1/11 · 'h' (0x68)",
            step_title=f"1. Cut Deck at Position {cut_pos}",
            step_sub="Top packet lifts and moves to the bottom based on input byte + top/mid/bottom cards",
            hex_str=hex_cut,
        )

        # 3. Byte 0 — Move 2: Overhand Packet Flip
        d1 = byte0["after_cut"]
        fs, fe = byte0["flip_start"], byte0["flip_end"]
        hex_flip = lehmer_hex(byte0["after_flip"])
        for f in range(42):
            t = ease(f / 41)
            lift = math.sin(t * math.pi)
            cards = []
            # Non-flipped cards stay in ribbon
            for slot, cid in enumerate(d1):
                if not (fs <= slot < fe):
                    cards.append((cid, *ribbon_pos(slot), False))
            # Flipped packet lifts, reverses order smoothly, and lands
            packet_len = fe - fs
            lifted = []
            for k in range(packet_len):
                slot = fs + k
                target = fe - 1 - k
                cid = d1[slot]
                x0, y0 = ribbon_pos(slot)
                x1, y1 = ribbon_pos(target)
                arc = -104 * lift - 16 * math.sin((k / max(1, packet_len - 1)) * math.pi) * lift
                lifted.append((cid, x0 + (x1 - x0) * t, y0 + arc, True))
            if t > 0.5:
                lifted.reverse()
            cards.extend(lifted)
            r.render_frame(
                cards,
                active_byte=0,
                done_bytes=0,
                phase_badge="Byte 1/11 · 'h' (0x68)",
                step_title=f"2. Overhand Packet Flip ({packet_len} cards)",
                step_sub=f"Lifts slots {fs}–{fe - 1} out of the deck and reverses their order",
                hex_str=hex_flip if t > 0.65 else hex_cut,
            )
        r.hold_deck(
            byte0["after_flip"],
            frames=FPS,
            active_byte=0,
            done_bytes=0,
            phase_badge="Byte 1/11 · 'h' (0x68)",
            step_title=f"2. Overhand Packet Flip ({packet_len} cards)",
            step_sub=f"Lifts slots {fs}–{fe - 1} out of the deck and reverses their order",
            hex_str=hex_flip,
        )

        # 4. Byte 0 — Move 3: Faro Shuffle (split halves + interleave!)
        d2 = byte0["after_flip"]
        in_shuf = byte0["in_shuf"]
        hex_faro = lehmer_hex(byte0["after_faro"])
        faro_name = "In-Shuffle" if in_shuf else "Out-Shuffle"
        for f in range(52):
            u = f / 51
            # Phase A (0..0.38): split into top/bottom halves
            # Phase B (0.38..1.0): interleave into centre ribbon
            cards = []
            if u < 0.38:
                t = ease(u / 0.38)
                for slot, cid in enumerate(d2):
                    x0, y0 = ribbon_pos(slot)
                    if slot < 26:
                        tx = 178 + slot * 34.0
                        ty = RIBBON_Y - 86
                    else:
                        tx = 178 + (slot - 26) * 34.0
                        ty = RIBBON_Y + 86
                    cards.append((cid, x0 + (tx - x0) * t, y0 + (ty - y0) * t, slot < 26))
            else:
                t = ease((u - 0.38) / 0.62)
                # Build in final slot order so z-order matches interleaved ribbon
                for final_slot, cid in enumerate(byte0["after_faro"]):
                    orig_slot = d2.index(cid)
                    if orig_slot < 26:
                        sx = 178 + orig_slot * 34.0
                        sy = RIBBON_Y - 86
                    else:
                        sx = 178 + (orig_slot - 26) * 34.0
                        sy = RIBBON_Y + 86
                    fx, fy = ribbon_pos(final_slot)
                    cards.append((cid, sx + (fx - sx) * t, sy + (fy - sy) * t, orig_slot < 26 and t < 0.85))
            r.render_frame(
                cards,
                active_byte=0,
                done_bytes=0,
                phase_badge="Byte 1/11 · 'h' (0x68)",
                step_title=f"3. Faro {faro_name}",
                step_sub="Splits the deck into two exact 26-card halves and interleaves them 1-by-1",
                hex_str=hex_faro if u > 0.75 else hex_flip,
            )
        r.hold_deck(
            byte0["after_faro"],
            frames=FPS,
            active_byte=0,
            done_bytes=0,
            phase_badge="Byte 1/11 · 'h' (0x68)",
            step_title=f"3. Faro {faro_name}",
            step_sub="Splits the deck into two exact 26-card halves and interleaves them 1-by-1",
            hex_str=hex_faro,
        )

        # 5. Byte 0 — Move 4: Card Swap
        d3 = byte0["after_faro"]
        si, sj = byte0["swap_i"], byte0["swap_j"]
        hex_swap = lehmer_hex(byte0["after_swap"])
        for f in range(38):
            t = ease(f / 37)
            lift = math.sin(t * math.pi)
            cards = []
            for slot, cid in enumerate(d3):
                if slot not in (si, sj):
                    cards.append((cid, *ribbon_pos(slot), False))
            xi, yi = ribbon_pos(si)
            xj, yj = ribbon_pos(sj)
            cards.append((d3[si], xi + (xj - xi) * t, yi - 118 * lift, True))
            cards.append((d3[sj], xj + (xi - xj) * t, yj + 118 * lift, True))
            r.render_frame(
                cards,
                active_byte=0,
                done_bytes=0,
                phase_badge="Byte 1/11 · 'h' (0x68)",
                step_title=f"4. Card Swap (Slot {si} & Slot {sj})",
                step_sub="Two data-dependent cards trade places across the deck",
                hex_str=hex_swap if t > 0.65 else hex_faro,
            )
        r.hold_deck(
            byte0["after_swap"],
            frames=FPS,
            active_byte=0,
            done_bytes=0,
            phase_badge="Byte 1/11 · 'h' (0x68)",
            step_title=f"4. Card Swap (Slot {si} & Slot {sj})",
            step_sub="Two data-dependent cards trade places across the deck",
            hex_str=hex_swap,
        )

        # 6. Fast-forward remaining bytes ('e', 'l', 'l', 'o', ' ', 'w', 'o', 'r', 'l', 'd')
        prev_deck = byte0["after_swap"]
        for idx, (b, next_deck) in enumerate(rest_bytes, start=1):
            ch_disp = "·" if b == 32 else chr(b)
            next_pos = {cid: i for i, cid in enumerate(next_deck)}
            for f in range(6):
                t = ease(f / 5)
                cards = []
                for slot, cid in enumerate(prev_deck):
                    x0, y0 = ribbon_pos(slot)
                    x1, y1 = ribbon_pos(next_pos[cid])
                    bump = -30 * math.sin(t * math.pi) * ((slot % 3) - 1)
                    cards.append((cid, x0 + (x1 - x0) * t, y0 + bump, False))
                r.render_frame(
                    cards,
                    active_byte=idx,
                    done_bytes=idx,
                    phase_badge=f"Byte {idx + 1}/11 · '{ch_disp}' (0x{b:02x})",
                    step_title="Absorbing Remaining Input Bytes…",
                    step_sub="Repeating Cut, Overhand Flip, Faro Shuffle, and Swap for every byte",
                    hex_str=lehmer_hex(next_deck) if f >= 3 else lehmer_hex(prev_deck),
                )
            prev_deck = next_deck
        r.hold_deck(
            prev_deck,
            frames=FPS,
            active_byte=None,
            done_bytes=len(INPUT_TEXT),
            phase_badge="11/11 bytes absorbed",
            step_title="All Input Bytes Absorbed",
            step_sub="Repeating Cut, Overhand Flip, Faro Shuffle, and Swap for every byte",
            hex_str=lehmer_hex(prev_deck),
        )

        # 7. Dealer Mixing Rounds — Showcase Round 1 Pile Deal
        r0 = dealer_rounds[0]
        src_p = r0["after_pass"]
        num_piles = r0["piles"]
        dst_p = r0["after_pile"]
        hex_pile = lehmer_hex(dst_p)
        pile_xs = [
            175 + p * ((W - 350 - CARD_W) / max(1, num_piles - 1))
            for p in range(num_piles)
        ]

        for f in range(56):
            u = f / 55
            cards = []
            if u < 0.45:
                t = ease(u / 0.45)
                for slot, cid in enumerate(src_p):
                    p = slot % num_piles
                    row = slot // num_piles
                    x0, y0 = ribbon_pos(slot)
                    tx = pile_xs[p] + row * 4.5
                    ty = 198 + row * 14.0
                    cards.append((cid, x0 + (tx - x0) * t, y0 + (ty - y0) * t, p % 2 == 1))
            elif u < 0.62:
                # Brief hold showing the dealt piles
                for slot, cid in enumerate(src_p):
                    p = slot % num_piles
                    row = slot // num_piles
                    tx = pile_xs[p] + row * 4.5
                    ty = 198 + row * 14.0
                    cards.append((cid, tx, ty, p % 2 == 1))
            else:
                t = ease((u - 0.62) / 0.38)
                src_slot = {cid: i for i, cid in enumerate(src_p)}
                for final_slot, cid in enumerate(dst_p):
                    s = src_slot[cid]
                    p = s % num_piles
                    row = s // num_piles
                    sx = pile_xs[p] + row * 4.5
                    sy = 198 + row * 14.0
                    fx, fy = ribbon_pos(final_slot)
                    cards.append((cid, sx + (fx - sx) * t, sy + (fy - sy) * t, p % 2 == 1 and t < 0.8))
            r.render_frame(
                cards,
                active_byte=None,
                done_bytes=len(INPUT_TEXT),
                phase_badge="Dealer Mixing · Round 1/7",
                step_title=f"Dealer Mixing: {num_piles}-Pile Deal & Gather",
                step_sub="Deals into piles, flips odd piles, then runs a Mongean shuffle (×7 rounds)",
                hex_str=hex_pile if u > 0.7 else lehmer_hex(src_p),
            )
        r.hold_deck(
            dst_p,
            frames=FPS,
            active_byte=None,
            done_bytes=len(INPUT_TEXT),
            phase_badge="Dealer Mixing · Round 1/7",
            step_title=f"Dealer Mixing: {num_piles}-Pile Deal & Gather",
            step_sub="Deals into piles, flips odd piles, then runs a Mongean shuffle (×7 rounds)",
            hex_str=hex_pile,
        )

        # 8. Fast pulse through Rounds 2..7
        prev_r = r0["after_mongean"]
        for rd in dealer_rounds[1:]:
            rn = rd["round"] + 1
            nxt = rd["after_mongean"]
            nxt_pos = {cid: i for i, cid in enumerate(nxt)}
            for f in range(6):
                t = ease(f / 5)
                cards = []
                for slot, cid in enumerate(prev_r):
                    x0, y0 = ribbon_pos(slot)
                    x1, y1 = ribbon_pos(nxt_pos[cid])
                    wave = math.sin(t * math.pi) * (38 if slot % 2 == 0 else -38)
                    cards.append((cid, x0 + (x1 - x0) * t, y0 + wave, False))
                r.render_frame(
                    cards,
                    active_byte=None,
                    done_bytes=len(INPUT_TEXT),
                    phase_badge=f"Dealer Mixing · Round {rn}/7",
                    step_title=f"Finalisation Mixing (Round {rn}/7)",
                    step_sub="Self-driven passes + pile deals + Mongean shuffles for full avalanche",
                    hex_str=lehmer_hex(nxt) if f >= 3 else lehmer_hex(prev_r),
                )
            prev_r = nxt

        # 9. Final Permutation -> Lehmer Code -> Digest (4.0s hold)
        r.hold_deck(
            final_deck,
            frames=96,
            active_byte=None,
            done_bytes=len(INPUT_TEXT),
            phase_badge="Lehmer Code · 29 bytes",
            step_title="Final Shuffled Deck = Your Hash Digest",
            step_sub="Bijectively encodes the final 52-card permutation into a 29-byte hex digest",
            hex_str=final_hex,
            final_glow=True,
        )

        # Encode high-quality GIF via ffmpeg palettegen + paletteuse
        palette = Path(td) / "palette.png"
        subprocess.run(
            [
                "ffmpeg",
                "-y",
                "-framerate",
                str(FPS),
                "-i",
                str(Path(td) / "frame_%04d.png"),
                "-vf",
                "palettegen=max_colors=128:stats_mode=diff",
                str(palette),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        subprocess.run(
            [
                "ffmpeg",
                "-y",
                "-framerate",
                str(FPS),
                "-i",
                str(Path(td) / "frame_%04d.png"),
                "-i",
                str(palette),
                "-lavfi",
                "paletteuse=dither=none:diff_mode=rectangle",
                str(OUT_GIF),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        size_kb = OUT_GIF.stat().st_size / 1024
        print(f"Wrote {OUT_GIF} ({r.frame_idx} frames, {r.frame_idx / FPS:.1f}s, {size_kb:.0f} KB)")


if __name__ == "__main__":
    render_all()
