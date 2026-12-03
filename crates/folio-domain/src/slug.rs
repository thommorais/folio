use std::fmt;

use crate::{DomainError, DomainResult};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Slug(String);

impl Slug {
    pub fn parse(value: &str) -> DomainResult<Self> {
        let value = value.trim();
        if value.is_empty() {
            return Err(DomainError::Required { field: "slug" });
        }
        if value.len() > 80 {
            return Err(DomainError::TooLong {
                field: "slug",
                max: 80,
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
        let value = slug::slugify(title);
        if value.is_empty() {
            return Err(DomainError::Invalid {
                field: "slug",
                reason: "title has no slug characters".to_string(),
            });
        }
        Self::parse(&value)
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
    fn rejects_bad_slugs() {
        assert!(Slug::parse("").is_err());
        assert!(Slug::parse("Bad Slug").is_err());
        assert!(Slug::parse("-bad").is_err());
        assert!(Slug::parse("bad-").is_err());
        assert!(Slug::parse("bad--slug").is_err());
    }
}
