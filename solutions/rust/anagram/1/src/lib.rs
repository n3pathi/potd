use std::collections::HashSet;

pub fn anagrams_for<'a>(word: &str, possible_anagrams: &[&'a str]) -> HashSet<&'a str> {
    let normalized = word.to_lowercase();
    let pattern = sorted(&normalized);
    possible_anagrams
        .iter()
        .copied()
        .filter(|candidate| {
            let candidate_lower = candidate.to_lowercase();
            candidate_lower != normalized && sorted(&candidate_lower) == pattern
        })
        .collect()
}

fn sorted(word: &str) -> Vec<char> {
    let mut v: Vec<char> = word.to_lowercase().chars().collect();
    v.sort_unstable();
    v
}
