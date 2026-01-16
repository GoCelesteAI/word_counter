mod counter;

use counter::{count_words, top_words};
use std::fs;

fn main() {
  let text = fs::read_to_string("sample.txt")
    .expect("Failed to read file");

  let counts = count_words(&text);
  let top = top_words(&counts, 5);

  println!("Word Frequency Counter");
  println!("======================\n");
  println!("Total unique words: {}\n", counts.len());
  println!("Top 5 words:");

  for (word, count) in top {
    println!("  {}: {}", word, count);
  }
}
