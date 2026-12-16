// use unicode_segmentation::UnicodeSegmentation;

pub fn reverse(input: &str) -> String {
    // input.graphemes(true).rev().collect()
    input.chars().rev().collect()
}
