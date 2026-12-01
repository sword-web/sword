use std::path::PathBuf;

use include_dir::{Dir, include_dir};
use serde_json::Value;
use tera::{Context, Tera};

use crate::error::{CliError, Result};

static TEMPLATES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/templates");

/// Renders the templates embedded in the binary.
#[derive(Default)]
pub struct TemplateCatalog;

/// A rendered template and the file it belongs to.
pub struct TemplateFile {
    pub to: PathBuf,
    pub contents: String,
}

impl TemplateCatalog {
    pub fn new() -> Self {
        Self
    }

    /// Renders a single template with `context`.
    pub fn file(&self, name: &str, context: &Value) -> Result<TemplateFile> {
        let source = TEMPLATES
            .get_file(format!("{name}.tera"))
            .and_then(|file| file.contents_utf8())
            .ok_or_else(|| CliError::TemplateNotFound {
                name: name.to_string(),
            })?;

        let context = Context::from_value(context.clone()).map_err(|source| CliError::Render {
            name: name.to_string(),
            source,
        })?;

        let rendered =
            Tera::one_off(source, &context, false).map_err(|source| CliError::Render {
                name: name.to_string(),
                source,
            })?;

        parse(name, &rendered)
    }
}

fn parse(name: &str, rendered: &str) -> Result<TemplateFile> {
    let (header, contents) =
        rendered
            .split_once("---\n")
            .ok_or_else(|| CliError::TemplateFormat {
                name: name.to_string(),
                reason: "missing the `---` separator".to_string(),
            })?;

    let to = header
        .lines()
        .find_map(|line| line.strip_prefix("to: "))
        .ok_or_else(|| CliError::TemplateFormat {
            name: name.to_string(),
            reason: "missing `to:`".to_string(),
        })?;

    Ok(TemplateFile {
        to: PathBuf::from(to.trim()),
        contents: contents.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use serde_json::json;

    #[test]
    fn renders_a_template_and_reads_the_destination() {
        let catalog = TemplateCatalog::new();
        let file = catalog.file("project/main/empty.rs", &json!({})).unwrap();

        assert_eq!(file.to, Path::new("src/main.rs"));
        assert!(file.contents.contains("Application::builder()"));
    }

    #[test]
    fn rejects_a_template_without_metadata() {
        assert!(parse("demo", "no separator").is_err());
        assert!(parse("demo", "other: value\n---\nbody").is_err());
    }

    #[test]
    fn fails_for_an_unknown_template() {
        let catalog = TemplateCatalog::new();

        assert!(catalog.file("missing", &json!({})).is_err());
    }
}
