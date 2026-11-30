use proc_macro2::LineColumn;
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{File, ImplItem, Item, ItemImpl, ItemUse, UseTree};

/// An edit that could not be applied to a source file.
#[derive(Debug, thiserror::Error)]
pub enum EditError {
    #[error("the file is not valid Rust: {0}")]
    Parse(String),

    #[error("the file has no `impl Module` block")]
    MissingImpl,

    #[error("the file has no `{0}` method")]
    MissingMethod(&'static str),

    #[error("the file has no `.build()` call")]
    MissingBuilder,

    #[error("the file has no `{0}` enum")]
    MissingEnum(String),
}

/// Whether a generated import is re-exported.
#[derive(Clone, Copy)]
pub enum Visibility {
    Private,
    Public,
}

/// A method that registers generated items.
#[derive(Clone, Copy)]
pub enum Registry {
    Controllers,
    Components,
    Providers,
}

impl Registry {
    fn method(self) -> &'static str {
        match self {
            Self::Controllers => "register_controllers",
            Self::Components => "register_components",
            Self::Providers => "register_providers",
        }
    }

    fn signature(self) -> &'static str {
        match self {
            Self::Controllers => "fn register_controllers(controllers: &ControllerRegistry)",
            Self::Components => "fn register_components(components: &ComponentRegistry)",
            Self::Providers => {
                "async fn register_providers(config: &Config, providers: &ProviderRegistry)"
            }
        }
    }
}

/// Inserts `mod <name>;` among the module declarations, in alphabetical order.
pub fn declare_module(source: &str, name: &str) -> Result<String, EditError> {
    let source = Source::parse(source)?;

    if source
        .file
        .items
        .iter()
        .any(|item| matches!(item, Item::Mod(item) if item.content.is_none() && item.ident == name))
    {
        return Ok(source.text.to_string());
    }

    let modules: Vec<(String, usize, usize)> = source
        .file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Mod(item) if item.content.is_none() => Some((
                item.ident.to_string(),
                source.line_start(item.span().start().line),
                source.line_end(item.span().end().line),
            )),
            _ => None,
        })
        .collect();

    if modules.is_empty() {
        let offset = source.top_offset();

        return Ok(source.insert(offset, &format!("mod {name};\n\n")));
    }

    let offset = modules
        .iter()
        .find(|(current, _, _)| current.as_str() > name)
        .map_or_else(
            || modules.last().expect("the module list is not empty").2,
            |(_, start, _)| *start,
        );

    Ok(source.insert(offset, &format!("mod {name};\n")))
}

/// Inserts a self import in alphabetical order. When the file has no matching
/// imports, the line goes after the last `use`.
pub fn import(
    source: &str,
    module: &str,
    types: &str,
    visibility: Visibility,
) -> Result<String, EditError> {
    let source = Source::parse(source)?;
    let public = matches!(visibility, Visibility::Public);
    let prefix = if public { "pub use" } else { "use" };
    let line = format!("{prefix} self::{module}::{types};");

    if source.text.lines().any(|current| current.trim() == line) {
        return Ok(source.text.to_string());
    }

    let imports: Vec<(String, usize, usize)> = source
        .file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Use(item) if is_public(item) == public && is_self_use(item) => {
                let span = item.span();

                Some((
                    source.line_text(span.start().line).trim().to_string(),
                    source.line_start(span.start().line),
                    source.line_end(span.end().line),
                ))
            }
            _ => None,
        })
        .collect();

    let group: Vec<&(String, usize, usize)> = first_group(&imports);

    if let Some(offset) = group
        .iter()
        .find(|(current, _, _)| current > &line)
        .map(|(_, start, _)| *start)
        .or_else(|| group.last().map(|(_, _, end)| *end))
    {
        return Ok(source.insert(offset, &format!("{line}\n")));
    }

    let offset = source
        .file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Use(item) if public || matches!(item.vis, syn::Visibility::Inherited) => {
                Some(source.line_end(item.span().end().line))
            }
            _ => None,
        })
        .next_back()
        .unwrap_or_else(|| source.top_offset());

    let spaced = offset > 0 && !source.text[..offset].ends_with("\n\n");

    Ok(source.insert(
        offset,
        &format!("{}{line}\n", if spaced { "\n" } else { "" }),
    ))
}

/// Inserts `statement` inside the method declared by `registry`, creating the
/// method when the file does not have it yet.
pub fn register(source: &str, registry: Registry, statement: &str) -> Result<String, EditError> {
    if source
        .lines()
        .any(|current| current.trim() == statement.trim())
    {
        return Ok(source.to_string());
    }

    let source = Source::parse(source)?;
    let imp = module_impl(&source.file).ok_or(EditError::MissingImpl)?;
    let impl_indent = source.indent_at(imp.span().start());

    if let Some(method) = method(imp, registry.method()) {
        let open = method.block.brace_token.span.open().start();
        let close = method.block.brace_token.span.close().start();

        if open.line == close.line {
            let indent = source.indent_at(open);
            let replacement = format!("\n{indent}    {}\n{indent}", statement.trim());

            return Ok(source.replace(source.offset(open) + 1, source.offset(close), &replacement));
        }

        let indent = source.indent_at(close);
        let offset = source.line_start(close.line);

        return Ok(source.insert(offset, &format!("{indent}    {}\n", statement.trim())));
    }

    let open = imp.brace_token.span.open().start();
    let close = imp.brace_token.span.close().start();
    let method_indent = format!("{impl_indent}    ");
    let body_indent = format!("{impl_indent}        ");
    let method = format!(
        "{method_indent}{} {{\n{body_indent}{}\n{method_indent}}}",
        registry.signature(),
        statement.trim()
    );

    if open.line == close.line {
        let replacement = format!("\n{method}\n{impl_indent}");

        return Ok(source.replace(source.offset(open) + 1, source.offset(close), &replacement));
    }

    Ok(source.insert(source.line_start(close.line), &format!("\n{method}\n")))
}

/// Inserts a variant before the closing brace of `enum_name`.
pub fn add_variant(source: &str, enum_name: &str, variant: &str) -> Result<String, EditError> {
    let source = Source::parse(source)?;

    let item = source
        .file
        .items
        .iter()
        .find_map(|item| match item {
            Item::Enum(item) if item.ident == enum_name => Some(item),
            _ => None,
        })
        .ok_or_else(|| EditError::MissingEnum(enum_name.to_string()))?;

    let open = item.brace_token.span.open().start();
    let close = item.brace_token.span.close().start();
    let indent = source.indent_at(open);
    let variant_indent = format!("{indent}    ");
    let rendered = variant
        .lines()
        .map(|line| format!("{variant_indent}{line}"))
        .collect::<Vec<_>>()
        .join("\n");

    if open.line == close.line {
        return Ok(source.replace(
            source.offset(open) + 1,
            source.offset(close),
            &format!("\n{rendered}\n{indent}"),
        ));
    }

    Ok(source.insert(source.line_start(close.line), &format!("{rendered}\n")))
}

/// Adds `.with_module::<path>()` before `.build()` in the builder chain.
pub fn register_module(source: &str, path: &str) -> Result<String, EditError> {
    let source = Source::parse(source)?;
    let target = format!(".with_module::<{path}>()");

    if source.text.contains(&target) {
        return Ok(source.text.to_string());
    }

    let call = build_call(&source.file).ok_or(EditError::MissingBuilder)?;
    let receiver = call.receiver.as_ref();
    let start = source.offset(receiver.span().start());
    let end = source.offset(receiver.span().end());
    let dot = source.offset(call.dot_token.span().start());

    let head = &source.text[start..end];
    let base_indent = source.indent_at(receiver.span().start());
    let chain_indent = format!("{base_indent}    ");
    let (base, chain) = match head.split_once(".with_module") {
        Some((base, chain)) => (base.trim_end(), format!(".with_module{chain}")),
        None => (head, String::new()),
    };

    let mut replacement = String::from(base);

    if !chain.is_empty() {
        replacement.push('\n');
        replacement.push_str(&chain_indent);
        replacement.push_str(&chain);
    }

    replacement.push('\n');
    replacement.push_str(&chain_indent);
    replacement.push_str(&target);
    replacement.push('\n');
    replacement.push_str(&chain_indent);

    Ok(source.replace(start, dot, &replacement))
}

fn first_group(imports: &[(String, usize, usize)]) -> Vec<&(String, usize, usize)> {
    let mut group: Vec<&(String, usize, usize)> = Vec::new();

    for item in imports {
        match group.last() {
            Some(previous) if item.1 == previous.2 => group.push(item),
            Some(_) => break,
            None => group.push(item),
        }
    }

    group
}

fn is_self_use(item: &ItemUse) -> bool {
    matches!(&item.tree, UseTree::Path(path) if path.ident == "self")
}

fn is_public(item: &ItemUse) -> bool {
    matches!(item.vis, syn::Visibility::Public(_))
}

fn module_impl(file: &File) -> Option<&ItemImpl> {
    file.items.iter().find_map(|item| match item {
        Item::Impl(item)
            if item.trait_.as_ref().is_some_and(|(_, path, _)| {
                path.segments
                    .last()
                    .is_some_and(|segment| segment.ident == "Module")
            }) =>
        {
            Some(item)
        }
        _ => None,
    })
}

fn method<'a>(imp: &'a ItemImpl, name: &str) -> Option<&'a syn::ImplItemFn> {
    imp.items.iter().find_map(|item| match item {
        ImplItem::Fn(method) if method.sig.ident == name => Some(method),
        _ => None,
    })
}

struct BuildCall<'a> {
    found: Option<&'a syn::ExprMethodCall>,
}

impl<'ast> Visit<'ast> for BuildCall<'ast> {
    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        if self.found.is_none() && node.method == "build" {
            self.found = Some(node);
        }

        syn::visit::visit_expr_method_call(self, node);
    }
}

fn build_call(file: &File) -> Option<&syn::ExprMethodCall> {
    let mut visitor = BuildCall { found: None };
    visitor.visit_file(file);

    visitor.found
}

struct Source<'a> {
    text: &'a str,
    file: File,
    line_starts: Vec<usize>,
}

impl<'a> Source<'a> {
    fn parse(text: &'a str) -> Result<Self, EditError> {
        let file = syn::parse_file(text).map_err(|error| EditError::Parse(error.to_string()))?;
        let mut line_starts = vec![0];
        line_starts.extend(text.match_indices('\n').map(|(index, _)| index + 1));

        Ok(Self {
            text,
            file,
            line_starts,
        })
    }

    fn offset(&self, position: LineColumn) -> usize {
        self.line_start(position.line) + position.column
    }

    fn line_start(&self, line: usize) -> usize {
        self.line_starts[line - 1]
    }

    fn line_end(&self, line: usize) -> usize {
        self.line_starts
            .get(line)
            .copied()
            .unwrap_or(self.text.len())
    }

    fn line_text(&self, line: usize) -> &str {
        &self.text[self.line_start(line)..self.line_end(line)]
    }

    fn indent_at(&self, position: LineColumn) -> String {
        let line = self.line_text(position.line);
        let indent = line.len() - line.trim_start().len();

        " ".repeat(indent)
    }

    fn top_offset(&self) -> usize {
        self.file
            .attrs
            .last()
            .map_or(0, |attribute| self.line_end(attribute.span().end().line))
    }

    fn insert(&self, offset: usize, contents: &str) -> String {
        let mut output = String::with_capacity(self.text.len() + contents.len());

        output.push_str(&self.text[..offset]);
        output.push_str(contents);
        output.push_str(&self.text[offset..]);

        output
    }

    fn replace(&self, start: usize, end: usize, contents: &str) -> String {
        let mut output = String::with_capacity(self.text.len() + contents.len());

        output.push_str(&self.text[..start]);
        output.push_str(contents);
        output.push_str(&self.text[end..]);

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declares_modules_in_order() {
        let source = "mod controller;\nmod users;\n\nuse sword::prelude::*;\n";

        let updated = declare_module(source, "admin").unwrap();

        assert_eq!(
            updated,
            "mod admin;\nmod controller;\nmod users;\n\nuse sword::prelude::*;\n"
        );
    }

    #[test]
    fn declares_a_module_at_the_top() {
        let source = "use sword::prelude::*;\n";

        let updated = declare_module(source, "users").unwrap();

        assert_eq!(updated, "mod users;\n\nuse sword::prelude::*;\n");
    }

    #[test]
    fn imports_a_private_type() {
        let source = "use sword::prelude::*;\n\nuse self::controller::UsersController;\n";

        let updated = import(source, "admin", "AdminController", Visibility::Private).unwrap();

        assert_eq!(
            updated,
            "use sword::prelude::*;\n\nuse self::admin::AdminController;\nuse self::controller::UsersController;\n"
        );
    }

    #[test]
    fn imports_a_public_type_in_order() {
        let source = "pub use self::entity::User;\npub use self::service::UsersService;\n";

        let updated = import(source, "repository", "UsersRepository", Visibility::Public).unwrap();

        assert_eq!(
            updated,
            "pub use self::entity::User;\npub use self::repository::UsersRepository;\npub use self::service::UsersService;\n"
        );
    }

    #[test]
    fn imports_after_the_last_use_without_a_group() {
        let source = "use sword::prelude::*;\n";

        let updated = import(
            source,
            "database",
            "{Database, DatabaseConfig}",
            Visibility::Public,
        )
        .unwrap();

        assert_eq!(
            updated,
            "use sword::prelude::*;\n\npub use self::database::{Database, DatabaseConfig};\n"
        );
    }

    #[test]
    fn registers_in_an_existing_method() {
        let source = "\
impl Module for UsersModule {
    fn register_controllers(controllers: &ControllerRegistry) {
        controllers.register::<UsersController>();
    }
}
";

        let updated = register(
            source,
            Registry::Controllers,
            "controllers.register::<AdminController>();",
        )
        .unwrap();

        assert_eq!(
            updated,
            "\
impl Module for UsersModule {
    fn register_controllers(controllers: &ControllerRegistry) {
        controllers.register::<UsersController>();
        controllers.register::<AdminController>();
    }
}
"
        );
    }

    #[test]
    fn creates_the_method_in_an_empty_impl() {
        let source = "impl Module for SharedModule {}\n";

        let updated = register(
            source,
            Registry::Providers,
            "providers.register(Database::new(config.expect::<DatabaseConfig>()));",
        )
        .unwrap();

        assert_eq!(
            updated,
            "\
impl Module for SharedModule {
    async fn register_providers(config: &Config, providers: &ProviderRegistry) {
        providers.register(Database::new(config.expect::<DatabaseConfig>()));
    }
}
"
        );
    }

    #[test]
    fn creates_a_method_before_an_existing_one() {
        let source = "\
impl Module for UsersModule {
    fn register_components(components: &ComponentRegistry) {
        components.register::<UsersService>();
    }
}
";

        let updated = register(
            source,
            Registry::Providers,
            "providers.register(Database::new(config.expect::<DatabaseConfig>()));",
        )
        .unwrap();

        assert_eq!(
            updated,
            "\
impl Module for UsersModule {
    fn register_components(components: &ComponentRegistry) {
        components.register::<UsersService>();
    }

    async fn register_providers(config: &Config, providers: &ProviderRegistry) {
        providers.register(Database::new(config.expect::<DatabaseConfig>()));
    }
}
"
        );
    }

    #[test]
    fn expands_an_empty_method_body() {
        let source = "\
impl Module for UsersModule {
    fn register_components(components: &ComponentRegistry) {}
}
";

        let updated = register(
            source,
            Registry::Components,
            "components.register::<Hasher>();",
        )
        .unwrap();

        assert_eq!(
            updated,
            "\
impl Module for UsersModule {
    fn register_components(components: &ComponentRegistry) {
        components.register::<Hasher>();
    }
}
"
        );
    }

    #[test]
    fn adds_a_module_to_an_inline_chain() {
        let source = "\
async fn main() -> Result<(), Error> {
    let application = Application::builder()?.with_module::<AppModule>().build()?;

    application.run().await
}
";

        let updated = register_module(source, "users::UsersModule").unwrap();

        assert_eq!(
            updated,
            "\
async fn main() -> Result<(), Error> {
    let application = Application::builder()?
        .with_module::<AppModule>()
        .with_module::<users::UsersModule>()
        .build()?;

    application.run().await
}
"
        );
    }

    #[test]
    fn adds_a_module_to_a_multiline_chain() {
        let source = "\
async fn main() -> Result<(), Error> {
    let application = Application::builder()?
        .with_module::<AppModule>()
        .build()?;

    application.run().await
}
";

        let updated = register_module(source, "users::UsersModule").unwrap();

        assert_eq!(
            updated,
            "\
async fn main() -> Result<(), Error> {
    let application = Application::builder()?
        .with_module::<AppModule>()
        .with_module::<users::UsersModule>()
        .build()?;

    application.run().await
}
"
        );
    }

    #[test]
    fn ignores_repeated_edits() {
        let source = "mod admin;\n\nuse self::admin::AdminController;\n";

        assert_eq!(declare_module(source, "admin").unwrap(), source);
        assert_eq!(
            import(source, "admin", "AdminController", Visibility::Private).unwrap(),
            source
        );
    }

    #[test]
    fn fails_for_invalid_sources() {
        assert!(matches!(
            declare_module("mod {", "admin"),
            Err(EditError::Parse(_))
        ));
        assert!(matches!(
            register("pub struct Users;", Registry::Controllers, "x;"),
            Err(EditError::MissingImpl)
        ));
        assert!(matches!(
            register_module("fn main() {}", "users::UsersModule"),
            Err(EditError::MissingBuilder)
        ));
    }
}
