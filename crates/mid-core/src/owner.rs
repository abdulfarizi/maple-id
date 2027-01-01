use crate::config::OWNER_FP;

pub fn owner_fp(value: &str) -> String {
    let s = value.trim().to_lowercase();
    let mut h1: u32 = 0x811c9dc5;
    let mut h2: u32 = 5381;
    for c in s.chars() {
        let code = c as u32;
        h1 = (h1 ^ code).wrapping_mul(0x01000193);
        h2 = h2.wrapping_shl(5).wrapping_add(h2).wrapping_add(code);
    }
    format!("{:x}-{:x}-{}", h1, h2, s.chars().count())
}

pub fn is_owner_email(value: &str) -> bool {
    !value.is_empty() && owner_fp(value) == OWNER_FP
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_is_stable() {
        let fp = owner_fp("Example@Mail.com");
        assert!(fp.ends_with("-16"));
        assert!(!is_owner_email("nobody@example.com"));
    }
}
