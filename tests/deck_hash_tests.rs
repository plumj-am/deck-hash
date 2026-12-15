use std::collections::HashSet;

use deck_hash::{
   Card,
   DeckConfig,
   DeckHasher,
   DigestFormat,
   encoding,
};

fn assert_valid_deck(deck: &[Card], expected_len: usize) {
   assert_eq!(deck.len(), expected_len);
   let ids: HashSet<u8> = deck.iter().map(|c| c.id).collect();
   assert_eq!(
      ids.len(),
      expected_len,
      "deck must be a valid permutation with no duplicate or lost cards"
   );
   for id in 0..expected_len as u8 {
      assert!(ids.contains(&id), "missing card id {id}");
   }
}

#[test]
fn determinism_and_streaming() {
   let cfg = DeckConfig::default();
   let d1 = DeckHasher::hash(b"hello deck of cards", cfg);
   let d2 = DeckHasher::hash(b"hello deck of cards", cfg);
   assert_eq!(d1, d2);

   let mut streamer = DeckHasher::new(cfg);
   streamer.update(b"hello ");
   streamer.update(b"deck ");
   streamer.update(b"of cards");
   let d3 = streamer.finalize();
   assert_eq!(d1, d3);
}

#[test]
fn deck_permutation_invariants_all_modes() {
   let configs = [
      DeckConfig {
         jokers:       false,
         mode_256:     false,
         final_rounds: 7,
      },
      DeckConfig {
         jokers:       true,
         mode_256:     false,
         final_rounds: 7,
      },
      DeckConfig {
         jokers:       false,
         mode_256:     true,
         final_rounds: 7,
      },
      DeckConfig {
         jokers:       true,
         mode_256:     true,
         final_rounds: 7,
      },
   ];

   for cfg in configs {
      let digest = DeckHasher::hash(b"shuffle me nicely", cfg);
      let expected_cards = if cfg.jokers { 54 } else { 52 };
      assert_valid_deck(digest.deck(), expected_cards);

      let expected_bytes = if cfg.mode_256 {
         32
      } else if cfg.jokers {
         30
      } else {
         29
      };
      assert_eq!(digest.to_bytes().len(), expected_bytes);
      assert_eq!(digest.to_hex().len(), expected_bytes * 2);

      if cfg.mode_256 {
         let down_count = digest.deck().iter().filter(|c| c.face_down).count();
         assert!(
            down_count > 0 && down_count < expected_cards,
            "256-bit mode should flip a mix of cards face-down (got {down_count})"
         );
      } else {
         assert!(
            digest.deck().iter().all(|c| !c.face_down),
            "standard mode should keep all cards face-up"
         );
      }
   }
}

#[test]
fn lehmer_code_identity_and_reverse() {
   let ordered: Vec<Card> = (0..52_u8).map(Card::new).collect();
   let zero = encoding::lehmer_bytes(&ordered);
   assert_eq!(zero.len(), 29);
   assert!(
      zero.iter().all(|&b| b == 0),
      "ordered deck should map to Lehmer 0"
   );

   let mut swap_last = ordered;
   swap_last.swap(50, 51);
   let one = encoding::lehmer_bytes(&swap_last);
   assert_eq!(one[28], 1);
   assert!(one[..28].iter().all(|&b| b == 0));

   let reversed: Vec<Card> = (0..52_u8).rev().map(Card::new).collect();
   let max_val = encoding::lehmer_bytes(&reversed);
   assert_eq!(max_val.len(), 29);
   assert_eq!(&max_val[23..29], &[0xFF; 6]);
   assert!(max_val[0] > 0);
}

#[test]
fn digest_formats_and_no_unicode_knights() {
   let cfg = DeckConfig {
      jokers:       true,
      mode_256:     false,
      final_rounds: 7,
   };
   let digest = DeckHasher::hash(b"format check", cfg);

   let icons = digest.format(DigestFormat::Icons);
   assert_eq!(icons.split_whitespace().count(), 54);
   assert!(icons.contains("🃏B"));
   assert!(icons.contains("🃏R"));
   assert!(icons.contains('♠'));
   assert!(icons.contains('♥'));
   assert!(icons.contains('♣'));
   assert!(icons.contains('♦'));

   let ascii = digest.format(DigestFormat::Ascii);
   assert!(ascii.is_ascii());
   assert_eq!(ascii.split_whitespace().count(), 54);
   assert!(ascii.contains("JB"));
   assert!(ascii.contains("JR"));

   let unicode = digest.format(DigestFormat::Unicode);
   assert_eq!(unicode.split_whitespace().count(), 54);
   for ch in unicode.chars() {
      let cp = ch as u32;
      assert!(
         !matches!(cp, 0x1F0AC | 0x1F0BC | 0x1F0CC | 0x1F0DC),
         "unexpected Unicode Knight glyph U+{cp:X}"
      );
   }

   let b64 = digest.format(DigestFormat::Base64);
   assert_eq!(b64.len() % 4, 0);
   assert!(
      b64.bytes()
         .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=')
   );
}

#[test]
fn domain_separation() {
   let std_cfg = DeckConfig::default();
   assert_ne!(
      DeckHasher::hash(b"abc", std_cfg).to_hex(),
      DeckHasher::hash(b"abc\0", std_cfg).to_hex()
   );
   assert_ne!(
      DeckHasher::hash(b"", std_cfg).to_hex(),
      DeckHasher::hash(b"\0", std_cfg).to_hex()
   );
}

#[test]
fn avalanche_effect_256_mode() {
   let cfg = DeckConfig {
      jokers:       false,
      mode_256:     true,
      final_rounds: 7,
   };

   let mut total_flips = 0_usize;
   let mut total_bits = 0_usize;

   for sample in 0_u32..64 {
      let mut input = format!("deck-hash-avalanche-sample-{sample:03}").into_bytes();
      let h1 = DeckHasher::hash(&input, cfg).to_bytes();

      let byte_idx = (sample as usize) % input.len();
      let bit_idx = (sample as usize) % 8;
      input[byte_idx] ^= 1_u8 << bit_idx;
      let h2 = DeckHasher::hash(&input, cfg).to_bytes();

      for (&a, &b) in h1.iter().zip(h2.iter()) {
         total_flips += (a ^ b).count_ones() as usize;
      }
      total_bits += h1.len() * 8;
   }

   let flip_ratio = total_flips as f64 / total_bits as f64;
   assert!(
      (0.45_f64..=0.55_f64).contains(&flip_ratio),
      "expected ~50% avalanche bit flip rate, got {:.2}%",
      flip_ratio * 100.0_f64
   );
}
