mod context;
mod expand;
mod parsing;

use proc_macro::TokenStream;

use crate::shared::{Result, cmeta::CMetaStack};

pub use self::context::WebRouteContext;
pub use self::parsing::{ParsedRouteAttribute, RequestMode};

/// Entry point for `#[get]`, `#[post]`, ... route attributes.
pub fn expand_route(method: &str, attr: TokenStream, item: TokenStream) -> Result<TokenStream> {
    // Handshake: leave the method untouched when expanded outside the controller context.
    if CMetaStack::get("web", "controller_name").is_none() {
        return Ok(item);
    }

    let parsed = ParsedRouteAttribute::parse(method, attr, item)?;
    Ok(expand::expand_web_attribute(&parsed).into())
}
