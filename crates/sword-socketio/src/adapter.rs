#[cfg(not(feature = "adapter-redis"))]
mod local;

#[cfg(feature = "adapter-redis")]
mod redis;

use serde::{Deserialize, Serialize};
use socketioxide::SocketIoBuilder;
use socketioxide::adapter::{Adapter as SocketIoAdapter, Emitter};
use socketioxide_core::adapter::CoreAdapter;
use sword_core::{ConfigProblem, Error};

#[cfg(feature = "adapter-redis")]
pub use self::redis::RedisAdapterSection;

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

#[cfg(not(feature = "adapter-redis"))]
pub type ActiveBackend = local::LocalBackend;

#[cfg(feature = "adapter-redis")]
pub type ActiveBackend = redis::RedisBackend;
pub type DefaultAdapter = <ActiveBackend as AdapterBackend>::Adapter;

pub type SocketRef = socketioxide::extract::SocketRef<DefaultAdapter>;
pub type SocketIo = socketioxide::SocketIo<DefaultAdapter>;
pub type SocketIoLayer = socketioxide::layer::SocketIoLayer<DefaultAdapter>;

#[allow(type_alias_bounds)]
pub type SocketIoBuild<A: SocketIoAdapter> = (
    socketioxide::layer::SocketIoLayer<A>,
    socketioxide::SocketIo<A>,
);

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "kebab-case")]
pub struct SocketIoAdapterConfig {
    #[cfg(feature = "adapter-redis")]
    pub redis: Option<RedisAdapterSection>,
}

impl SocketIoAdapterConfig {
    #[cfg(feature = "adapter-redis")]
    pub(crate) fn check(&self, problems: &mut Vec<ConfigProblem>) {
        let Some(redis) = &self.redis else {
            problems.push(
                ConfigProblem::new(
                    "adapter.redis",
                    "`[socketio.adapter.redis]` is required when the `adapter-redis` feature is enabled",
                )
                .with_hint(
                    "Add the section with a `url` such as redis://127.0.0.1:6379?protocol=resp3",
                ),
            );
            return;
        };

        redis.check(problems);
    }

    #[cfg(not(feature = "adapter-redis"))]
    pub(crate) fn check(&self, _problems: &mut Vec<ConfigProblem>) {}

    #[cfg(feature = "adapter-redis")]
    pub(crate) fn name(&self) -> &'static str {
        if self.redis.is_some() {
            "redis"
        } else {
            "unconfigured"
        }
    }

    #[cfg(not(feature = "adapter-redis"))]
    pub(crate) fn name(&self) -> &'static str {
        "local"
    }
}

#[cfg(all(test, feature = "adapter-redis"))]
mod tests {
    use super::*;

    #[test]
    fn redis_section_is_required() {
        let mut problems = Vec::new();
        SocketIoAdapterConfig::default().check(&mut problems);

        assert!(
            problems
                .iter()
                .any(|problem| problem.key == Some("adapter.redis"))
        );
    }
}
