pub fn count_vowels(input: &str) -> usize {
    input
        .chars()
        .filter(|c| matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u'))
        .count()
}

#[cfg(test)]
mod tests {
    use super::count_vowels;

    #[test]
    fn empty_string_has_no_vowels() {
        assert_eq!(count_vowels(""), 0);
    }

    #[test]
    fn counts_vowels_in_hello() {
        assert_eq!(count_vowels("hello"), 2);
    }
}
