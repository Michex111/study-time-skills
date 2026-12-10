//! Small helpers shared by several modules.

/// Lowercase ASCII slug: letters and digits, single hyphens.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        out.push_str("course");
    }
    out
}

/// A rough token estimate (about 4 characters per token for English text).
pub fn estimate_tokens(s: &str) -> usize {
    s.chars().count().div_ceil(4)
}

#[cfg(test)]
mod tests {
    #[test]
    fn slugs() {
        assert_eq!(super::slug("MECH 2100"), "mech-2100");
        assert_eq!(super::slug("  Thermo: I!! "), "thermo-i");
        assert_eq!(super::slug("***"), "course");
    }
}
