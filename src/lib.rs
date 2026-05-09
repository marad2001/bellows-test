pub fn add_one(n: i32) -> i32 {
    n + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_one_returns_n_plus_one_for_five() {
        assert_eq!(add_one(5), 6);
    }

    // deliberately failing for slice-5 smoke test of Bellows's cargo test gate; do not fix
    #[test]
    fn add_one_deliberately_fails_for_smoke_test() {
        assert_eq!(add_one(5), 7);
    }
}
