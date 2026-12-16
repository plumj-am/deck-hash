use deck_hash::{
   DeckConfig,
   DeckHasher,
};

fn main() {
   let input = std::env::args()
      .nth(1)
      .unwrap_or_else(|| "hello world".to_owned());
   print!("{}", DeckHasher::trace(input.as_bytes(), DeckConfig::default()));
}
