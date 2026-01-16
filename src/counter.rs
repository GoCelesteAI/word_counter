use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, usize> {
  let mut counts: HashMap<String, usize> = HashMap::new();

  for word in text.split_whitespace() {
    let clean = word
      .to_lowercase()
      .chars()
      .filter(|c| c.is_alphabetic())
      .collect::<String>();

    if !clean.is_empty() {
      *counts.entry(clean).or_insert(0) += 1;
    }
  }

  counts
}

pub fn top_words(
  counts: &HashMap<String, usize>,
  n: usize,
) -> Vec<(&String, &usize)> {
  let mut sorted: Vec<_> = counts.iter().collect();
  sorted.sort_by(|a, b| b.1.cmp(a.1));
  sorted.into_iter().take(n).collect()
}
