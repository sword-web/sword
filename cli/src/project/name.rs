use cruet::Inflector;
use heck::{ToKebabCase, ToPascalCase, ToSnakeCase};

use crate::error::{CliError, Result};

/// A component name normalized for files and Rust identifiers.
#[derive(Debug, Clone)]
pub struct Name {
    kebab: String,
    snake: String,
    pascal: String,
}

impl Name {
    /// Validates `input` and derives its snake_case and PascalCase forms.
    pub fn parse(input: &str) -> Result<Self> {
        let raw = input.trim();

        if let Some(reason) = Self::validate(raw) {
            return Err(CliError::InvalidName {
                name: input.to_string(),
                reason: reason.to_string(),
            });
        }

        let snake = ToSnakeCase::to_snake_case(raw);

        Ok(Self {
            kebab: ToKebabCase::to_kebab_case(raw),
            pascal: ToPascalCase::to_pascal_case(raw),
            snake,
        })
    }

    /// The kebab-case form, used for crates and directories.
    pub fn kebab(&self) -> &str {
        &self.kebab
    }

    /// The snake_case form, used for files and modules.
    pub fn snake(&self) -> &str {
        &self.snake
    }

    /// The PascalCase form, used for Rust types.
    pub fn pascal(&self) -> &str {
        &self.pascal
    }

    /// The singular PascalCase form, used for the entity type.
    pub fn singular_pascal(&self) -> String {
        ToPascalCase::to_pascal_case(self.snake.to_singular().as_str())
    }

    /// The singular snake_case form, used in messages.
    pub fn singular_snake(&self) -> String {
        self.snake.to_singular()
    }

    fn validate(raw: &str) -> Option<&'static str> {
        if raw.is_empty() {
            return Some("the name cannot be empty");
        }

        if !raw
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Some("use only letters, digits, `-` or `_`");
        }

        if raw.starts_with('-') || raw.starts_with('_') || raw.ends_with('-') || raw.ends_with('_')
        {
            return Some("the name cannot start or end with `-` or `_`");
        }

        if raw.starts_with(|c: char| c.is_ascii_digit()) {
            return Some("the name cannot start with a digit");
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_names_to_rust_cases() {
        let name = Name::parse("user-profile").unwrap();
        assert_eq!(name.snake(), "user_profile");
        assert_eq!(name.pascal(), "UserProfile");
    }

    #[test]
    fn rejects_invalid_names() {
        for input in ["", "1user", "user/profile", "-user", "user-"] {
            assert!(Name::parse(input).is_err(), "{input} should be rejected");
        }
    }

    #[test]
    fn singularizes_irregular_names() {
        assert_eq!(Name::parse("statuses").unwrap().singular_pascal(), "Status");
        assert_eq!(
            Name::parse("categories").unwrap().singular_pascal(),
            "Category"
        );
    }
}
