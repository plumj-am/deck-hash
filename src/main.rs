use std::{
   fs::File,
   io::{
      self,
      Read as _,
   },
   path::PathBuf,
   process,
};

use deck_hash::{
   DeckConfig,
   DeckHasher,
   DigestFormat,
};
use pound::Parse;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutputFormat {
   Single(DigestFormat),
   All,
}

fn parse_output_format(s: &str) -> Result<OutputFormat, String> {
   if s.eq_ignore_ascii_case("all") {
      Ok(OutputFormat::All)
   } else {
      s.parse::<DigestFormat>().map(OutputFormat::Single)
   }
}

/// A silly 52!-state hashing algorithm powered by a virtual deck of cards.
#[derive(Parse, Debug)]
struct Cli {
   /// Output format: hex, base64, icons, ascii, unicode, or all
   #[pound(short, long, default = "all", parse = parse_output_format)]
   format: OutputFormat,

   /// Include Black and Red Jokers (54-card deck)
   #[pound(short, long)]
   jokers: bool,

   /// Enable 256-bit mode (cards flip face-up/face-down; exact 32-byte digest)
   #[pound(long = "256")]
   mode_256: bool,

   /// Number of finalisation mixing rounds ("Persi Diaconis's 7 riffles")
   #[pound(short, long, default = "7", parse = str::parse::<usize>)]
   rounds: usize,

   /// Read input bytes from a file path instead of an argument or stdin
   #[pound(short = 'i', long)]
   file: Option<PathBuf>,

   /// Show a 1-bit avalanche comparison against the input
   #[pound(long)]
   avalanche: bool,

   /// Input text to hash (reads from stdin if omitted and --file is not set)
   input: Option<String>,
}

fn read_input_bytes(cli: &Cli) -> io::Result<Vec<u8>> {
   if let Some(ref path) = cli.file {
      let mut buf = Vec::new();
      File::open(path)?.read_to_end(&mut buf)?;
      Ok(buf)
   } else if let Some(ref text) = cli.input {
      Ok(text.as_bytes().to_vec())
   } else {
      let mut buf = Vec::new();
      io::stdin().read_to_end(&mut buf)?;
      Ok(buf)
   }
}

fn print_digest(digest: &deck_hash::DeckDigest, format: OutputFormat) {
   match format {
      OutputFormat::Single(fmt) => println!("{}", digest.format(fmt)),
      OutputFormat::All => {
         println!("hex:     {}", digest.to_hex());
         println!("base64:  {}", digest.to_base64());
         println!("icons:   {}", digest.to_icons());
         println!("ascii:   {}", digest.to_ascii());
         println!("unicode: {}", digest.to_unicode());
      },
   }
}

fn hamming_bits(a: &[u8], b: &[u8]) -> (usize, usize) {
   let mut diff = 0_usize;
   let total = a.len().min(b.len()) * 8;
   for (&x, &y) in a.iter().zip(b.iter()) {
      diff += (x ^ y).count_ones() as usize;
   }
   (diff, total)
}

fn main() {
   let cli = Cli::parse();

   let data = match read_input_bytes(&cli) {
      Ok(d) => d,
      Err(e) => {
         eprintln!("error reading input: {e}");
         process::exit(1);
      },
   };

   let config = DeckConfig {
      jokers:       cli.jokers,
      mode_256:     cli.mode_256,
      final_rounds: cli.rounds,
   };

   let digest = DeckHasher::hash(&data, config);
   print_digest(&digest, cli.format);

   if cli.avalanche {
      let mut mutated = if data.is_empty() {
         vec![0x01]
      } else {
         data.clone()
      };
      if !data.is_empty() {
         mutated[0] ^= 0x01;
      }
      let digest2 = DeckHasher::hash(&mutated, config);
      let b1 = digest.to_bytes();
      let b2 = digest2.to_bytes();
      let (diff, total) = hamming_bits(&b1, &b2);
      let pct = (diff as f64 / total as f64) * 100.0_f64;
      let same_pos = digest
         .deck()
         .iter()
         .zip(digest2.deck().iter())
         .filter(|(c1, c2)| c1 == c2)
         .count();

      println!();
      println!("--- 1-bit avalanche test ---");
      println!("mutated hex: {}", digest2.to_hex());
      println!("bit flips:   {diff}/{total} ({pct:.1}%)");
      println!(
         "cards still in same slot: {same_pos}/{}",
         digest.deck().len()
      );
   }
}
