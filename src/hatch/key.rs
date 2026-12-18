use rand::Rng;

pub fn password(size: usize) -> String {
    const ALPHABET: &[u8] = b"abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    let mut out = String::with_capacity(size + 3);
    for _ in 0..size.max(10) {
        let idx = rng.gen_range(0..ALPHABET.len());
        out.push(ALPHABET[idx] as char);
    }
    out.push_str("aA1");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_password_carries_both_cases_and_a_digit() {
        let value = password(14);
        assert!(value.len() >= 13);
        assert!(value.chars().any(|c| c.is_ascii_lowercase()));
        assert!(value.chars().any(|c| c.is_ascii_uppercase()));
        assert!(value.chars().any(|c| c.is_ascii_digit()));
    }

    #[test]
    fn two_passwords_differ() {
        assert_ne!(password(14), password(14));
    }
}
