mod local;

use socketioxide::SocketIoBuilder;
use socketioxide::adapter::{Adapter as SocketIoAdapter, Emitter};
use socketioxide_core::adapter::CoreAdapter;
use sword_core::Error;

use crate::config::SocketIoServerConfig;

pub trait AdapterBackend {
    type Adapter: SocketIoAdapter;

    fn build_layer(
        builder: SocketIoBuilder,
        config: &SocketIoServerConfig,
    ) -> Result<SocketIoBuild<Self::Adapter>, Error>;

    fn wait_for_namespace(
        init: <Self::Adapter as CoreAdapter<Emitter>>::InitRes,
        namespace: &str,
    ) -> Result<(), Error>;
}

pub type ActiveBackend = local::LocalBackend;
pub type DefaultAdapter = <ActiveBackend as AdapterBackend>::Adapter;

pub type SocketRef = socketioxide::extract::SocketRef<DefaultAdapter>;
pub type SocketIo = socketioxide::SocketIo<DefaultAdapter>;
pub type SocketIoLayer = socketioxide::layer::SocketIoLayer<DefaultAdapter>;

#[allow(type_alias_bounds)]
pub type SocketIoBuild<A: SocketIoAdapter> = (
    socketioxide::layer::SocketIoLayer<A>,
    socketioxide::SocketIo<A>,
);
