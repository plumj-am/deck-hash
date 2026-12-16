use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suit {
   Spades   = 0,
   Hearts   = 1,
   Clubs    = 2,
   Diamonds = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
   Standard { suit: Suit, rank: u8 },
   BlackJoker,
   RedJoker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
   /// 0..52 for standard cards, 52 = Black Joker, 53 = Red Joker.
   id:            u8,
   pub face_down: bool,
}

impl Card {
   pub const BLACK_JOKER_ID: u8 = 52;
   pub const RED_JOKER_ID: u8 = 53;

   #[must_use]
   pub const fn new(id: u8) -> Self {
      assert!(id <= Self::RED_JOKER_ID, "card id must be in 0..=53");
      Self {
         id,
         face_down: false,
      }
   }

   #[must_use]
   pub const fn id(self) -> u8 {
      self.id
   }

   #[must_use]
   pub const fn kind(self) -> CardKind {
      match self.id {
         0..=51 => {
            let suit = match self.id / 13 {
               0 => Suit::Spades,
               1 => Suit::Hearts,
               2 => Suit::Clubs,
               _ => Suit::Diamonds,
            };
            let rank = (self.id % 13) + 1;
            CardKind::Standard { suit, rank }
         },
         Self::BLACK_JOKER_ID => CardKind::BlackJoker,
         _ => CardKind::RedJoker,
      }
   }

   pub fn write_icon(self, out: &mut impl fmt::Write, show_orientation: bool) -> fmt::Result {
      if show_orientation && self.face_down {
         out.write_char('↓')?;
      }
      match self.kind() {
         CardKind::Standard { suit, rank } => {
            out.write_str(rank_str(rank))?;
            let suit_icon = match suit {
               Suit::Spades => '♠',
               Suit::Hearts => '♥',
               Suit::Clubs => '♣',
               Suit::Diamonds => '♦',
            };
            out.write_char(suit_icon)?;
         },
         CardKind::BlackJoker => out.write_str("🃏B")?,
         CardKind::RedJoker => out.write_str("🃏R")?,
      }
      Ok(())
   }

   pub fn write_ascii(self, out: &mut impl fmt::Write, show_orientation: bool) -> fmt::Result {
      let down = show_orientation && self.face_down;
      match self.kind() {
         CardKind::Standard { suit, rank } => {
            out.write_str(rank_str(rank))?;
            let sc = match (suit, down) {
               (Suit::Spades, false) => 'S',
               (Suit::Hearts, false) => 'H',
               (Suit::Clubs, false) => 'C',
               (Suit::Diamonds, false) => 'D',
               (Suit::Spades, true) => 's',
               (Suit::Hearts, true) => 'h',
               (Suit::Clubs, true) => 'c',
               (Suit::Diamonds, true) => 'd',
            };
            out.write_char(sc)
         },
         CardKind::BlackJoker => out.write_str(if down { "jb" } else { "JB" }),
         CardKind::RedJoker => out.write_str(if down { "jr" } else { "JR" }),
      }
   }

   pub fn write_unicode(self, out: &mut impl fmt::Write, show_orientation: bool) -> fmt::Result {
      let ch = match self.kind() {
         CardKind::Standard { suit, rank } => {
            let base: u32 = match suit {
               Suit::Spades => 0x1F0A0,
               Suit::Hearts => 0x1F0B0,
               Suit::Diamonds => 0x1F0C0,
               Suit::Clubs => 0x1F0D0,
            };
            let offset: u32 = match rank {
               1..=11 => u32::from(rank),
               // Unicode Playing Cards puts a Knight at 0x0C, so Q is 0x0D and
               // K is 0x0E.
               12 => 0x0D,
               13 => 0x0E,
               _ => 1,
            };
            char::from_u32(base + offset).unwrap_or('?')
         },
         CardKind::BlackJoker => '\u{1F0CF}',
         CardKind::RedJoker => '\u{1F0BF}',
      };
      if show_orientation && self.face_down {
         out.write_char('↓')?;
      }
      out.write_char(ch)?;
      Ok(())
   }

   #[must_use]
   pub fn format_icon(self, show_orientation: bool) -> String {
      let mut s = String::with_capacity(8);
      let _ = self.write_icon(&mut s, show_orientation);
      s
   }

   #[must_use]
   pub fn format_ascii(self, show_orientation: bool) -> String {
      let mut s = String::with_capacity(3);
      let _ = self.write_ascii(&mut s, show_orientation);
      s
   }

   #[must_use]
   pub fn format_unicode(self, show_orientation: bool) -> String {
      let mut s = String::with_capacity(7);
      let _ = self.write_unicode(&mut s, show_orientation);
      s
   }
}

const fn rank_str(rank: u8) -> &'static str {
   match rank {
      1 => "A",
      2 => "2",
      3 => "3",
      4 => "4",
      5 => "5",
      6 => "6",
      7 => "7",
      8 => "8",
      9 => "9",
      10 => "10",
      11 => "J",
      12 => "Q",
      13 => "K",
      _ => "?",
   }
}

impl fmt::Display for Card {
   fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      self.write_icon(f, self.face_down)
   }
}
