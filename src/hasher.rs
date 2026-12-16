use core::fmt;

use super::{
   card::Card,
   encoding,
};

const MAX_DECK_LEN: usize = 54;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Deck {
   cards: [Card; MAX_DECK_LEN],
   len:   usize,
}

impl Deck {
   fn new(jokers: bool) -> Self {
      let len = if jokers { 54 } else { 52 };
      let mut cards = [Card::new(0); MAX_DECK_LEN];
      for (i, slot) in cards[..len].iter_mut().enumerate() {
         *slot = Card::new(i as u8);
      }
      Self { cards, len }
   }

   const fn len(&self) -> usize {
      self.len
   }

   fn as_slice(&self) -> &[Card] {
      &self.cards[..self.len]
   }

   fn as_mut_slice(&mut self) -> &mut [Card] {
      &mut self.cards[..self.len]
   }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeckConfig {
   pub jokers:       bool,
   pub mode_256:     bool,
   pub final_rounds: usize,
}

impl Default for DeckConfig {
   fn default() -> Self {
      Self {
         jokers:       false,
         mode_256:     false,
         final_rounds: 7,
      }
   }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DigestFormat {
   Hex,
   Base64,
   Icons,
   Ascii,
   Unicode,
}

impl core::str::FromStr for DigestFormat {
   type Err = String;

   fn from_str(s: &str) -> Result<Self, Self::Err> {
      match s.to_ascii_lowercase().as_str() {
         "hex" => Ok(Self::Hex),
         "base64" | "b64" => Ok(Self::Base64),
         "icons" | "icon" | "suits" => Ok(Self::Icons),
         "ascii" | "text" => Ok(Self::Ascii),
         "unicode" | "cards" | "emoji" => Ok(Self::Unicode),
         other => {
            Err(format!(
               "unknown format '{other}' (expected: hex, base64, icons, ascii, unicode)"
            ))
         },
      }
   }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeckDigest {
   deck:   Deck,
   config: DeckConfig,
}

impl DeckDigest {
   #[must_use]
   pub fn deck(&self) -> &[Card] {
      self.deck.as_slice()
   }

   #[must_use]
   pub fn to_bytes(&self) -> Vec<u8> {
      if self.config.mode_256 {
         encoding::digest_256_bytes(self.deck.as_slice()).to_vec()
      } else {
         encoding::lehmer_bytes(self.deck.as_slice())
      }
   }

   #[must_use]
   pub fn to_hex(&self) -> String {
      encoding::to_hex(&self.to_bytes())
   }

   #[must_use]
   pub fn to_base64(&self) -> String {
      encoding::to_base64(&self.to_bytes())
   }

   fn format_deck(&self, write_card: fn(Card, &mut String, bool) -> fmt::Result) -> String {
      let show_orient = self.config.mode_256;
      let mut out = String::with_capacity(self.deck.len() * 6);
      for (i, &card) in self.deck.as_slice().iter().enumerate() {
         if i > 0 {
            out.push(' ');
         }
         let _ = write_card(card, &mut out, show_orient);
      }
      out
   }

   #[must_use]
   pub fn to_icons(&self) -> String {
      self.format_deck(Card::write_icon)
   }

   #[must_use]
   pub fn to_ascii(&self) -> String {
      self.format_deck(Card::write_ascii)
   }

   #[must_use]
   pub fn to_unicode(&self) -> String {
      self.format_deck(Card::write_unicode)
   }

   #[must_use]
   pub fn format(&self, fmt: DigestFormat) -> String {
      match fmt {
         DigestFormat::Hex => self.to_hex(),
         DigestFormat::Base64 => self.to_base64(),
         DigestFormat::Icons => self.to_icons(),
         DigestFormat::Ascii => self.to_ascii(),
         DigestFormat::Unicode => self.to_unicode(),
      }
   }
}

impl fmt::Display for DeckDigest {
   fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      f.write_str(&self.to_hex())
   }
}

#[derive(Clone, Copy, Debug)]
pub struct DeckHasher {
   deck:           Deck,
   config:         DeckConfig,
   bytes_absorbed: u64,
}

impl Default for DeckHasher {
   fn default() -> Self {
      Self::new(DeckConfig::default())
   }
}

impl DeckHasher {
   pub fn new(config: DeckConfig) -> Self {
      Self {
         deck: Deck::new(config.jokers),
         config,
         bytes_absorbed: 0,
      }
   }

   #[must_use]
   pub fn hash(data: &[u8], config: DeckConfig) -> DeckDigest {
      let mut hasher = Self::new(config);
      hasher.update(data);
      hasher.finalise()
   }

   pub fn update(&mut self, data: &[u8]) {
      for &byte in data {
         self.absorb_byte(byte);
         self.bytes_absorbed = self.bytes_absorbed.wrapping_add(1);
      }
   }

   fn absorb_trailer(&mut self) {
      let config_flags = u8::from(self.config.jokers) | (u8::from(self.config.mode_256) << 1);
      let mut trailer = [0_u8; 17];
      trailer[..8].copy_from_slice(&self.bytes_absorbed.to_le_bytes());
      trailer[8..16].copy_from_slice(&(self.config.final_rounds as u64).to_le_bytes());
      trailer[16] = config_flags;
      for b in trailer {
         self.absorb_byte(b);
      }
   }

   fn dealer_pass(&mut self, round: usize) -> usize {
      let n = self.deck.len();
      for idx in 0..n {
         let c = self.deck.as_slice()[idx];
         let orient_bit = if c.face_down { 0xA5 } else { 0x5A };
         let salt = c
            .id()
            .wrapping_mul(29)
            .wrapping_add((round as u8).wrapping_mul(17))
            .wrapping_add(idx as u8)
            ^ orient_bit;
         self.absorb_byte(salt);
      }
      3 + ((self.deck.as_slice()[0].id() as usize + round) % 5)
   }

   #[must_use]
   pub fn finalise(mut self) -> DeckDigest {
      self.absorb_trailer();
      for round in 0..self.config.final_rounds {
         let piles = self.dealer_pass(round);
         self.pile_deal(piles, (round & 1) == 1);
         self.mongean_shuffle();
         if self.config.jokers {
            self.joker_hop();
         }
      }
      DeckDigest {
         deck:   self.deck,
         config: self.config,
      }
   }

   fn compute_byte_params(&self, byte: u8) -> (usize, usize, usize, bool, usize, usize, u8) {
      let n = self.deck.len();
      let cards = self.deck.as_slice();
      let top = cards[0].id();
      let mid = cards[n / 2].id();
      let bot = cards[n - 1].id();
      let orient_mix = if cards[0].face_down { 0x81 } else { 0x00 }
         ^ if cards[n / 2].face_down { 0x42 } else { 0x00 };

      let m = byte.wrapping_add(top).wrapping_mul(37).wrapping_add(mid)
         ^ bot.rotate_left(3)
         ^ orient_mix;

      let cut_pos = (m as usize) % n;
      let start = ((byte as usize) + (top as usize)) % n;
      let len = 2 + ((m as usize) % 13);
      let in_shuffle = ((byte ^ m) & 1) == 1;
      let i = ((byte as usize).wrapping_mul(5) + (mid as usize)) % n;
      let j = ((m as usize).wrapping_mul(7) + (bot as usize) + 1) % n;

      (cut_pos, start, len, in_shuffle, i, j, m)
   }

   fn absorb_byte(&mut self, byte: u8) {
      let (cut_pos, start, len, in_shuffle, i, j, m) = self.compute_byte_params(byte);

      self.cut(cut_pos);
      self.overhand_flip(start, len);
      self.faro_shuffle(in_shuffle);
      self.card_swap(i, j);

      if self.config.jokers && m.trailing_zeros() >= 2 {
         self.joker_hop();
      }
   }

   fn cut(&mut self, pos: usize) {
      let n = self.deck.len();
      if n == 0 {
         return;
      }
      self.deck.as_mut_slice().rotate_left(pos % n);
   }

   fn faro_shuffle(&mut self, in_shuffle: bool) {
      let n = self.deck.len();
      let half = n / 2;
      let src = self.deck.as_slice();
      let mut next = [Card::new(0); MAX_DECK_LEN];
      for i in 0..half {
         if in_shuffle {
            next[2 * i] = src[half + i];
            next[2 * i + 1] = src[i];
         } else {
            next[2 * i] = src[i];
            next[2 * i + 1] = src[half + i];
         }
      }
      self.deck.as_mut_slice().copy_from_slice(&next[..n]);
   }

   fn mongean_shuffle(&mut self) {
      let n = self.deck.len();
      let half = n / 2;
      let src = self.deck.as_slice();
      let mut next = [Card::new(0); MAX_DECK_LEN];
      for k in 0..half {
         next[half - 1 - k] = src[2 * k + 1];
         next[half + k] = src[2 * k];
      }
      self.deck.as_mut_slice().copy_from_slice(&next[..n]);
   }

   fn pile_deal(&mut self, num_piles: usize, reverse_order: bool) {
      let n = self.deck.len();
      let num_piles = num_piles.max(2);
      let src = self.deck.as_slice();
      let mut next = [Card::new(0); MAX_DECK_LEN];
      let mut write_pos = 0;

      for p_idx in 0..num_piles {
         let orig_pile = if reverse_order {
            num_piles - 1 - p_idx
         } else {
            p_idx
         };
         let start = write_pos;
         let mut i = orig_pile;
         while i < n {
            next[write_pos] = src[i];
            write_pos += 1;
            i += num_piles;
         }
         if p_idx % 2 == 1 {
            let pile = &mut next[start..write_pos];
            pile.reverse();
            if self.config.mode_256 {
               for c in pile {
                  c.face_down = !c.face_down;
               }
            }
         }
      }

      self.deck.as_mut_slice().copy_from_slice(&next[..n]);
   }

   fn overhand_flip(&mut self, start: usize, len: usize) {
      let n = self.deck.len();
      let len = len.min(n);
      let end = (start + len).min(n);
      let slice = &mut self.deck.as_mut_slice()[start..end];
      slice.reverse();
      if self.config.mode_256 {
         for card in slice {
            card.face_down = !card.face_down;
         }
      }
   }

   fn card_swap(&mut self, i: usize, j: usize) {
      let cards = self.deck.as_mut_slice();
      cards.swap(i, j);
      if self.config.mode_256 {
         cards[i].face_down = !cards[i].face_down;
      }
   }

   fn move_card_by(cards: &mut [Card], id: u8, step: usize) {
      let n = cards.len();
      if let Some(pos) = cards.iter().position(|c| c.id() == id) {
         let new_pos = (pos + step) % n;
         if new_pos > pos {
            cards[pos..=new_pos].rotate_left(1);
         } else if new_pos < pos {
            cards[new_pos..=pos].rotate_right(1);
         }
      }
   }

   fn joker_hop(&mut self) {
      let cards = self.deck.as_mut_slice();
      Self::move_card_by(cards, Card::BLACK_JOKER_ID, 1);
      Self::move_card_by(cards, Card::RED_JOKER_ID, 2);

      let p1 = cards.iter().position(|c| c.id() == Card::BLACK_JOKER_ID);
      let p2 = cards.iter().position(|c| c.id() == Card::RED_JOKER_ID);
      if let (Some(a), Some(b)) = (p1, p2) {
         let n = cards.len();
         let (lo, hi) = if a < b { (a, b) } else { (b, a) };
         let mut next = [Card::new(0); MAX_DECK_LEN];
         let tail_len = n - (hi + 1);
         let mid_len = hi - lo + 1;
         next[..tail_len].copy_from_slice(&cards[hi + 1..]);
         next[tail_len..tail_len + mid_len].copy_from_slice(&cards[lo..=hi]);
         next[tail_len + mid_len..n].copy_from_slice(&cards[..lo]);
         cards.copy_from_slice(&next[..n]);
      }
   }
}

#[cfg(feature = "trace")]
impl DeckHasher {
   /// Run the hash and emit tab-separated trace lines (`<event>\t<deck_csv>\t<hex>`)
   /// for visualisations.
   #[must_use]
   pub fn trace(data: &[u8], config: DeckConfig) -> String {
      use std::fmt::Write as _;

      let mut out = String::new();
      let mut emit = |tag: &str, h: &Self| {
         let hex = DeckDigest { deck: h.deck, config: h.config }.to_hex();
         let _ = write!(out, "{tag}\t");
         for (i, c) in h.deck.as_slice().iter().enumerate() {
            if i > 0 {
               out.push(',');
            }
            let _ = write!(out, "{}", c.id());
         }
         let _ = writeln!(out, "\t{hex}");
      };

      let mut h = Self::new(config);
      emit("init", &h);

      if let Some((&first, rest)) = data.split_first() {
         let n = h.deck.len();
         let (cut_pos, start, len, in_shuf, i, j, m) = h.compute_byte_params(first);
         h.cut(cut_pos);
         emit(&format!("cut {cut_pos}"), &h);
         h.overhand_flip(start, len);
         emit(&format!("flip {start} {}", (start + len.min(n)).min(n)), &h);
         h.faro_shuffle(in_shuf);
         emit(&format!("faro {}", u8::from(in_shuf)), &h);
         h.card_swap(i, j);
         if h.config.jokers && m.trailing_zeros() >= 2 {
            h.joker_hop();
         }
         emit(&format!("swap {i} {j}"), &h);
         h.bytes_absorbed = 1;

         for &b in rest {
            h.absorb_byte(b);
            h.bytes_absorbed = h.bytes_absorbed.wrapping_add(1);
            emit(&format!("byte {b}"), &h);
         }
      }

      h.absorb_trailer();
      for round in 0..h.config.final_rounds {
         let piles = h.dealer_pass(round);
         emit(&format!("pass {round} {piles}"), &h);
         h.pile_deal(piles, (round & 1) == 1);
         emit(&format!("pile {round} {piles}"), &h);
         h.mongean_shuffle();
         if h.config.jokers {
            h.joker_hop();
         }
         emit(&format!("mongean {round}"), &h);
      }

      out
   }
}
