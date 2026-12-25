use socketioxide::SocketIoBuilder;
use socketioxide::adapter::LocalAdapter;
use sword_core::Error;

use crate::adapter::{AdapterBackend, SocketIoBuild};
use crate::config::SocketIoServerConfig;

pub struct LocalBackend;

impl AdapterBackend for LocalBackend {
    type Adapter = LocalAdapter;

    fn build_layer(
        builder: SocketIoBuilder,
        _: &SocketIoServerConfig,
    ) -> Result<SocketIoBuild<Self::Adapter>, Error> {
        Ok(builder.with_adapter::<Self::Adapter>(()).build_layer())
    }

    fn wait_for_namespace(_: (), _: &str) -> Result<(), Error> {
        Ok(())
    }
}
