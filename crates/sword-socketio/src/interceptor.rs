use std::fmt::Display;

use socketioxide::adapter::Adapter as SocketIoSocketAdapter;

use sword_core::Interceptor;

use crate::adapter::DefaultAdapter;
use crate::extract::SocketContext;

/// An interceptor that is called when a new Socket.IO connection is established.
///
/// ## Example
/// ```rust,ignore
/// use sword::prelude::*;
///
/// #[derive(Interceptor)]
/// pub struct MyInterceptor;
///
/// impl OnConnect for MyInterceptor {
///     type Error = String;
///     async fn on_connect(&self, socket: SocketContext) -> Result<(), Self::Error> {
///         println!("New connection established: {}", socket.id());
///     }
/// }
/// ```
///
/// ## Applying the Interceptor
/// For Socket.IO controllers, apply this interceptor at controller level using
/// `#[interceptor(...)]` on the struct annotated with `#[controller(...)]`.
/// ```rust,ignore
/// use sword::prelude::*;
///
/// #[derive(Interceptor)]
/// pub struct MyInterceptor;
///
/// #[controller(kind = Controller::SocketIo, namespace = "/my_namespace")]
/// #[interceptor(MyInterceptor)]
/// pub struct MyController;
///
/// impl MyController {
///     #[on("connection")]
///     async fn handle_connection(&self, socket: SocketContext) {
///        // handle the initial connection (logging, authentication)
///     }
/// }
/// ```
#[allow(async_fn_in_trait)]
pub trait OnConnect<A = DefaultAdapter>: Interceptor
where
    A: SocketIoSocketAdapter,
{
    type Error: Display;

    async fn on_connect(&self, socket: SocketContext<A>) -> Result<(), Self::Error>;
}
