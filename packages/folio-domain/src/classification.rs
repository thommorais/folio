use std::collections::BTreeMap;

use crate::{DomainError, DomainResult};

pub const UNIT_TYPE: &str = "unit_type";
pub const IMPORTANCE: &str = "importance";
pub const PINNED: &str = "pinned";
pub const RULE: &str = "rule";
pub const HELD_RULE: &str = "held-rule";

const UNIT_TYPES: [&str; 8] = [
    "fact",
    "preference",
    "decision",
    "plan",
    "procedure",
    "learning",
    "context",
    "event",
];
const UNRATED: f64 = 0.5;

pub fn classification(
    unit_type: Option<&str>,
    importance: Option<&str>,
) -> DomainResult<BTreeMap<String, String>> {
    let mut meta = BTreeMap::new();
    if let Some(value) = unit_type {
        if !UNIT_TYPES.contains(&value) {
            return Err(DomainError::Invalid {
                field: "unit_type",
                reason: format!("use one of {}", UNIT_TYPES.join(", ")),
            });
        }
        meta.insert(UNIT_TYPE.to_string(), value.to_string());
    }
    if let Some(value) = importance {
        if !value
            .parse::<f64>()
            .is_ok_and(|number| (0.1..=1.0).contains(&number))
        {
            return Err(DomainError::Invalid {
                field: "importance",
                reason: "use a number from 0.1 to 1.0".to_string(),
            });
        }
        meta.insert(IMPORTANCE.to_string(), value.to_string());
    }
    Ok(meta)
}

pub fn importance_of(meta: &BTreeMap<String, String>) -> f64 {
    meta.get(IMPORTANCE)
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| value.is_finite())
        .map_or(UNRATED, |value| value.clamp(0.1, 1.0))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{IMPORTANCE, importance_of};

    #[test]
    fn a_stored_importance_stays_in_range() {
        for (stored, read) in [("90", 1.0), ("-4", 0.1), ("NaN", 0.5), ("high", 0.5)] {
            let meta = BTreeMap::from([(IMPORTANCE.to_string(), stored.to_string())]);
            assert_eq!(importance_of(&meta), read, "{stored}");
        }
    }
}
