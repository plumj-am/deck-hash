use base64::{
   Engine as _,
   engine::general_purpose::STANDARD as BASE64_STANDARD,
};
use num_bigint::BigUint;

use super::card::Card;

#[must_use]
pub const fn lehmer_byte_len(n: usize) -> usize {
   match n {
      52 => 29,
      54 => 30,
      _ => 32,
   }
}

#[must_use]
pub fn lehmer_uint(deck: &[Card]) -> BigUint {
   let n = deck.len();
   let mut used = vec![false; n];
   let mut acc = BigUint::ZERO;

   for (i, card) in deck.iter().enumerate() {
      let id = card.id() as usize;
      let digit = used[..id].iter().filter(|&&u| !u).count() as u32;
      used[id] = true;

      acc *= (n - i) as u32;
      acc += digit;
   }

   acc
}

#[must_use]
pub fn lehmer_bytes(deck: &[Card]) -> Vec<u8> {
   let out_len = lehmer_byte_len(deck.len());
   let raw = lehmer_uint(deck).to_bytes_be();
   let mut out = vec![0_u8; out_len];
   let offset = out_len.saturating_sub(raw.len());
   out[offset..].copy_from_slice(&raw);
   out
}

#[must_use]
pub fn digest_256_bytes(deck: &[Card]) -> [u8; 32] {
   let n = deck.len();
   let mut orient_mask: u64 = 0;
   for (i, card) in deck.iter().enumerate() {
      if card.face_down {
         orient_mask |= 1_u64 << i;
      }
   }

   let combined: BigUint = (lehmer_uint(deck) << n) | BigUint::from(orient_mask);
   let mut combined_le = combined.to_bytes_le();
   if combined_le.len() < 32 {
      combined_le.resize(32, 0);
   }

   let mut out = [0_u8; 32];
   out.copy_from_slice(&combined_le[..32]);

   for (i, &ov) in combined_le[32..].iter().enumerate() {
      out[(i * 7) % 32] ^= ov;
      out[(i * 13 + 5) % 32] ^= ov.rotate_left(3);
      out[(i * 19 + 11) % 32] ^= ov.rotate_right(2);
   }

   out.reverse();
   out
}

#[must_use]
pub fn to_hex(bytes: &[u8]) -> String {
   hex::encode(bytes)
}

#[must_use]
pub fn to_base64(bytes: &[u8]) -> String {
   BASE64_STANDARD.encode(bytes)
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn lehmer_code_identity_and_reverse() {
      let ordered: Vec<Card> = (0..52_u8).map(Card::new).collect();
      let zero = lehmer_bytes(&ordered);
      assert_eq!(zero.len(), 29);
      assert!(
         zero.iter().all(|&b| b == 0),
         "ordered deck should map to Lehmer 0"
      );

      let mut swap_last = ordered;
      swap_last.swap(50, 51);
      let one = lehmer_bytes(&swap_last);
      assert_eq!(one[28], 1);
      assert!(one[..28].iter().all(|&b| b == 0));

      let reversed: Vec<Card> = (0..52_u8).rev().map(Card::new).collect();
      let max_val = lehmer_bytes(&reversed);
      assert_eq!(max_val.len(), 29);
      assert_eq!(&max_val[23..29], &[0xFF; 6]);
      assert!(max_val[0] > 0);
   }
}
