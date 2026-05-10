pub fn count_vowels(input: &str) -> usize {
    input
        .chars()
        .filter(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'A' | 'E' | 'I' | 'O' | 'U'))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_string_has_no_vowels() {
        assert_eq!(count_vowels(""), 0);
    }

    #[test]
    fn counts_vowels_in_hello() {
        assert_eq!(count_vowels("hello"), 2);
    }

    #[test]
    fn counts_uppercase_vowels() {
        assert_eq!(count_vowels("AEIOU"), 5);
    }

    #[test]
    fn counts_mixed_case_vowels() {
        assert_eq!(count_vowels("Hello"), 2);
    }

    #[test]
    fn no_vowels_returns_zero() {
        assert_eq!(count_vowels("xyz"), 0);
    }
}
