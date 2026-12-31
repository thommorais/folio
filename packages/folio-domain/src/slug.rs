use std::fmt;

use crate::{DomainError, DomainResult};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Slug(String);

const MAX_LENGTH: usize = 80;
const SHORTENED_LENGTH: usize = 72;

impl Slug {
    pub fn parse(value: &str) -> DomainResult<Self> {
        let value = value.trim();
        if value.is_empty() {
            return Err(DomainError::Required { field: "slug" });
        }
        if value.len() > MAX_LENGTH {
            return Err(DomainError::TooLong {
                field: "slug",
                max: MAX_LENGTH,
            });
        }
        if !value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(DomainError::Invalid {
                field: "slug",
                reason: "use lowercase letters, digits and hyphens".to_string(),
            });
        }
        if value.starts_with('-') || value.ends_with('-') || value.contains("--") {
            return Err(DomainError::Invalid {
                field: "slug",
                reason: "hyphens cannot lead, trail or repeat".to_string(),
            });
        }
        Ok(Self(value.to_string()))
    }

    pub fn from_title(title: &str) -> DomainResult<Self> {
        let mut value = slug::slugify(title);
        if value.len() > MAX_LENGTH {
            value.truncate(SHORTENED_LENGTH);
            value.truncate(value.trim_end_matches('-').len());
        }
        if value.is_empty() {
            return Err(DomainError::Invalid {
                field: "slug",
                reason: "title has no slug characters".to_string(),
            });
        }
        Self::parse(&value)
    }

    pub fn numbered(&self, number: usize) -> DomainResult<Self> {
        let suffix = format!("-{number}");
        let kept: String = self.0.chars().take(MAX_LENGTH - suffix.len()).collect();
        Self::parse(&format!("{}{suffix}", kept.trim_end_matches('-')))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for Slug {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_title() {
        let slug = Slug::from_title("OAuth callback rejects state").unwrap();
        assert_eq!(slug.as_str(), "oauth-callback-rejects-state");
    }

    #[test]
    fn shortens_the_slug_of_a_long_title() {
        let kept = "a".repeat(80);
        assert_eq!(Slug::from_title(&kept).unwrap().as_str(), kept);
        let long = format!("{} {}", "a".repeat(71), "b".repeat(50));
        assert_eq!(Slug::from_title(&long).unwrap().as_str(), "a".repeat(71));
    }

    #[test]
    fn rejects_bad_slugs() {
        assert!(Slug::parse("").is_err());
        assert!(Slug::parse("Bad Slug").is_err());
        assert!(Slug::parse("-bad").is_err());
        assert!(Slug::parse("bad-").is_err());
        assert!(Slug::parse("bad--slug").is_err());
    }
}
