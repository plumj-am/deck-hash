use super::{
   card::Card,
   encoding,
};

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckDigest {
   deck:   Vec<Card>,
   config: DeckConfig,
}

impl DeckDigest {
   #[must_use]
   pub fn deck(&self) -> &[Card] {
      &self.deck
   }

   #[must_use]
   pub fn to_bytes(&self) -> Vec<u8> {
      if self.config.mode_256 {
         encoding::digest_256_bytes(&self.deck).to_vec()
      } else {
         encoding::lehmer_bytes(&self.deck)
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

   #[must_use]
   pub fn to_icons(&self) -> String {
      let show_orient = self.config.mode_256;
      self
         .deck
         .iter()
         .map(|c| c.format_icon(show_orient))
         .collect::<Vec<_>>()
         .join(" ")
   }

   #[must_use]
   pub fn to_ascii(&self) -> String {
      let show_orient = self.config.mode_256;
      self
         .deck
         .iter()
         .map(|c| c.format_ascii(show_orient))
         .collect::<Vec<_>>()
         .join(" ")
   }

   #[must_use]
   pub fn to_unicode(&self) -> String {
      let show_orient = self.config.mode_256;
      self
         .deck
         .iter()
         .map(|c| c.format_unicode(show_orient))
         .collect::<Vec<_>>()
         .join(" ")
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

#[derive(Clone, Debug)]
pub struct DeckHasher {
   deck:           Vec<Card>,
   config:         DeckConfig,
   bytes_absorbed: u64,
}

impl DeckHasher {
   pub fn new(config: DeckConfig) -> Self {
      let count = if config.jokers { 54_i32 } else { 52_i32 };
      let deck = (0..count as u8).map(Card::new).collect();
      Self {
         deck,
         config,
         bytes_absorbed: 0,
      }
   }

   #[must_use]
   pub fn hash(data: &[u8], config: DeckConfig) -> DeckDigest {
      let mut hasher = Self::new(config);
      hasher.update(data);
      hasher.finalize()
   }

   pub fn update(&mut self, data: &[u8]) {
      for &byte in data {
         self.absorb_byte(byte);
         self.bytes_absorbed = self.bytes_absorbed.wrapping_add(1);
      }
   }

   #[must_use]
   pub fn finalize(mut self) -> DeckDigest {
      let config_tag = u8::from(self.config.jokers)
         | (u8::from(self.config.mode_256) << 1_i32)
         | ((self.config.final_rounds as u8) << 2_i32);
      let mut trailer = [0_u8; 9];
      trailer[..8].copy_from_slice(&self.bytes_absorbed.to_le_bytes());
      trailer[8] = config_tag;

      for b in trailer {
         self.absorb_byte(b);
      }

      let n = self.deck.len();
      for round in 0..self.config.final_rounds {
         for idx in 0..n {
            let c = self.deck[idx];
            let orient_bit = if c.face_down { 0xA5 } else { 0x5A };
            let salt = c
               .id
               .wrapping_mul(29)
               .wrapping_add((round as u8).wrapping_mul(17))
               .wrapping_add(idx as u8)
               ^ orient_bit;
            self.absorb_byte(salt);
         }
         let piles = 3 + ((self.deck[0].id as usize + round) % 5);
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

   fn absorb_byte(&mut self, byte: u8) {
      let n = self.deck.len();
      let top = self.deck[0].id;
      let mid = self.deck[n / 2].id;
      let bot = self.deck[n - 1].id;
      let orient_mix = if self.deck[0].face_down { 0x81 } else { 0x00 }
         ^ if self.deck[n / 2].face_down {
            0x42
         } else {
            0x00
         };

      let m = byte.wrapping_add(top).wrapping_mul(37).wrapping_add(mid)
         ^ bot.rotate_left(3)
         ^ orient_mix;

      self.cut((m as usize) % n);

      let start = ((byte as usize) + (top as usize)) % n;
      let len = 2 + ((m as usize) % 13);
      self.overhand_flip(start, len);

      self.faro_shuffle(((byte ^ m) & 1) == 1);

      let i = ((byte as usize).wrapping_mul(5) + (mid as usize)) % n;
      let j = ((m as usize).wrapping_mul(7) + (bot as usize) + 1) % n;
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
      self.deck.rotate_left(pos % n);
   }

   fn faro_shuffle(&mut self, in_shuffle: bool) {
      let n = self.deck.len();
      let half = n / 2;
      let mut next = Vec::with_capacity(n);
      for i in 0..half {
         if in_shuffle {
            next.push(self.deck[half + i]);
            next.push(self.deck[i]);
         } else {
            next.push(self.deck[i]);
            next.push(self.deck[half + i]);
         }
      }
      self.deck = next;
   }

   fn mongean_shuffle(&mut self) {
      let n = self.deck.len();
      let mut next = Vec::with_capacity(n);
      let mut top_cards = Vec::with_capacity(n / 2);
      let mut bot_cards = Vec::with_capacity(n / 2);
      for (i, &card) in self.deck.iter().enumerate() {
         if i % 2 == 1 {
            top_cards.push(card);
         } else {
            bot_cards.push(card);
         }
      }
      top_cards.reverse();
      next.extend(top_cards);
      next.extend(bot_cards);
      self.deck = next;
   }

   fn pile_deal(&mut self, num_piles: usize, reverse_order: bool) {
      let num_piles = num_piles.max(2);
      let mut piles: Vec<Vec<Card>> = vec![Vec::new(); num_piles];
      for (i, &card) in self.deck.iter().enumerate() {
         piles[i % num_piles].push(card);
      }
      if reverse_order {
         piles.reverse();
      }
      let mut next = Vec::with_capacity(self.deck.len());
      for (p_idx, mut pile) in piles.into_iter().enumerate() {
         if p_idx % 2 == 1 {
            pile.reverse();
            if self.config.mode_256 {
               for c in &mut pile {
                  c.face_down = !c.face_down;
               }
            }
         }
         next.extend(pile);
      }
      self.deck = next;
   }

   fn overhand_flip(&mut self, start: usize, len: usize) {
      let n = self.deck.len();
      let len = len.min(n);
      let end = (start + len).min(n);
      let slice = &mut self.deck[start..end];
      slice.reverse();
      if self.config.mode_256 {
         for card in slice {
            card.face_down = !card.face_down;
         }
      }
   }

   fn card_swap(&mut self, i: usize, j: usize) {
      self.deck.swap(i, j);
      if self.config.mode_256 {
         self.deck[i].face_down = !self.deck[i].face_down;
      }
   }

   fn joker_hop(&mut self) {
      let n = self.deck.len();
      if let Some(pos) = self.deck.iter().position(|c| c.id == Card::BLACK_JOKER_ID) {
         let card = self.deck.remove(pos);
         let new_pos = (pos + 1) % n;
         self.deck.insert(new_pos, card);
      }
      if let Some(pos) = self.deck.iter().position(|c| c.id == Card::RED_JOKER_ID) {
         let card = self.deck.remove(pos);
         let new_pos = (pos + 2) % n;
         self.deck.insert(new_pos, card);
      }
      let p1 = self.deck.iter().position(|c| c.id == Card::BLACK_JOKER_ID);
      let p2 = self.deck.iter().position(|c| c.id == Card::RED_JOKER_ID);
      if let (Some(a), Some(b)) = (p1, p2) {
         let (lo, hi) = if a < b { (a, b) } else { (b, a) };
         let mut next = Vec::with_capacity(n);
         next.extend_from_slice(&self.deck[hi + 1..]);
         next.extend_from_slice(&self.deck[lo..=hi]);
         next.extend_from_slice(&self.deck[..lo]);
         self.deck = next;
      }
   }
}
