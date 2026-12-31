mod expand;
mod parsing;

use proc_macro::TokenStream;

use self::parsing::ParsedScheduleHandler;
use crate::shared::{Result, cmeta::CMetaStack};

pub use self::parsing::ScheduleKind;

pub fn expand_job_task(
    kind: ScheduleKind,
    attr: TokenStream,
    item: TokenStream,
) -> Result<TokenStream> {
    // Handshake: leave the method untouched when expanded outside the controller context.
    if CMetaStack::get("job_controller", "controller_ty").is_none() {
        return Ok(item);
    }

    let parsed = ParsedScheduleHandler::parse(&kind, attr, item)?;
    Ok(expand::expand_schedule_handler(parsed)?.into())
}
