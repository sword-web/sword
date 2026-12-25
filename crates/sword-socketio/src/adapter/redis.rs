use std::time::Duration;

use serde::{Deserialize, Serialize};
use socketioxide::SocketIoBuilder;
use socketioxide::adapter::Emitter;
use socketioxide_core::adapter::CoreAdapter;
use socketioxide_redis::{
    RedisAdapter, RedisAdapterConfig, RedisAdapterCtr, drivers::redis::redis_client,
};
use sword_core::{ConfigProblem, DiagnosticPhase, Error, TimeConfig, sword_error};

use crate::adapter::{AdapterBackend, SocketIoBuild};
use crate::config::SocketIoServerConfig;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "kebab-case")]
pub struct RedisAdapterSection {
    /// Redis connection URL. It must enable RESP3, e.g.
    /// `redis://127.0.0.1:6379?protocol=resp3`.
    pub url: String,

    /// Prefix used for the Redis channels.
    pub prefix: Option<String>,

    /// Timeout for adapter requests such as acknowledgements and room queries.
    #[serde(alias = "request_timeout")]
    pub request_timeout: Option<TimeConfig>,

    /// Size of the buffer used to receive acknowledgement responses.
    #[serde(alias = "ack_response_buffer")]
    pub ack_response_buffer: Option<usize>,

    /// Size of the buffer used to receive messages from Redis.
    #[serde(alias = "stream_buffer")]
    pub stream_buffer: Option<usize>,
}

impl RedisAdapterSection {
    pub(crate) fn check(&self, problems: &mut Vec<ConfigProblem>) {
        if self.url.trim().is_empty() {
            problems.push(
                ConfigProblem::new("adapter.redis.url", "`url` must not be empty")
                    .with_hint("Use a URL such as redis://127.0.0.1:6379?protocol=resp3"),
            );
        } else if !self.has_resp3_protocol(&self.url) {
            problems.push(
                ConfigProblem::new(
                    "adapter.redis.url",
                    "`url` must enable RESP3 with the `protocol=resp3` query parameter",
                )
                .with_hint("Use a URL such as redis://127.0.0.1:6379?protocol=resp3"),
            );
        }

        if self
            .prefix
            .as_deref()
            .is_some_and(|prefix| prefix.trim().is_empty())
        {
            problems.push(
                ConfigProblem::new("adapter.redis.prefix", "`prefix` must not be empty")
                    .with_hint("Remove the key to use the default prefix"),
            );
        }

        if self
            .request_timeout
            .as_ref()
            .is_some_and(|timeout| timeout.parsed == Duration::ZERO)
        {
            problems.push(
                ConfigProblem::new(
                    "adapter.redis.request-timeout",
                    "`request-timeout` must be greater than 0",
                )
                .with_hint("Remove the key to use its default, or set a positive duration"),
            );
        }

        if self.ack_response_buffer == Some(0) {
            problems.push(
                ConfigProblem::new(
                    "adapter.redis.ack-response-buffer",
                    "`ack-response-buffer` must be greater than 0",
                )
                .with_hint("Remove the key to use its default, or set a positive number"),
            );
        }

        if self.stream_buffer == Some(0) {
            problems.push(
                ConfigProblem::new(
                    "adapter.redis.stream-buffer",
                    "`stream-buffer` must be greater than 0",
                )
                .with_hint("Remove the key to use its default, or set a positive number"),
            );
        }
    }

    fn has_resp3_protocol(&self, url: &str) -> bool {
        url.split_once('?').is_some_and(|(_, query)| {
            query
                .split('&')
                .any(|parameter| parameter == "protocol=resp3" || parameter == "protocol=3")
        })
    }
}

pub struct RedisBackend;

impl AdapterBackend for RedisBackend {
    type Adapter = RedisAdapter<Emitter>;

    fn build_layer(
        builder: SocketIoBuilder,
        config: &SocketIoServerConfig,
    ) -> Result<SocketIoBuild<Self::Adapter>, Error> {
        let section = config.adapter.redis.as_ref().ok_or_else(|| {
            sword_error! {
                code: "sword.build.socketio.adapter",
                phase: DiagnosticPhase::Build,
                target: "socketio adapter",
                title: "Redis adapter configuration is missing",
                reason: "the `adapter-redis` feature is enabled but `[socketio.adapter.redis]` was not found",
                source: "RedisBackend::build_layer",
                hints: [
                    "Add a `[socketio.adapter.redis]` section with a `url` such as redis://127.0.0.1:6379?protocol=resp3",
                ],
            }
        })?;

        let client = redis_client::Client::open(section.url.as_str()).map_err(|err| {
            sword_error! {
                code: "sword.build.socketio.adapter",
                phase: DiagnosticPhase::Build,
                target: "socketio adapter",
                title: "Invalid Redis adapter URL",
                reason: err.to_string(),
                source: "RedisBackend::build_layer",
                hints: ["Check `[socketio.adapter.redis] url`"],
                cause: err,
            }
        })?;

        let mut adapter_config = RedisAdapterConfig::default();

        if let Some(prefix) = &section.prefix {
            adapter_config = adapter_config.with_prefix(prefix.clone());
        }

        if let Some(timeout) = &section.request_timeout {
            adapter_config = adapter_config.with_request_timeout(timeout.parsed);
        }

        if let Some(buffer) = section.ack_response_buffer {
            adapter_config = adapter_config.with_ack_response_buffer(buffer);
        }

        if let Some(buffer) = section.stream_buffer {
            adapter_config = adapter_config.with_stream_buffer(buffer);
        }

        let state = futures_lite::future::block_on(RedisAdapterCtr::new_with_redis_config(
            &client,
            adapter_config,
        ))
        .map_err(|err| {
            sword_error! {
                code: "sword.build.socketio.adapter",
                phase: DiagnosticPhase::Build,
                target: "socketio adapter",
                title: "Failed to connect to the Redis adapter",
                reason: err,
                source: "RedisBackend::build_layer",
                hints: [
                    "Ensure Redis is running and reachable at the configured URL",
                    "Check `[socketio.adapter.redis] url`",
                ],
            }
        })?;

        let (layer, io) = builder.with_adapter::<Self::Adapter>(state).build_layer();

        Ok((layer, io))
    }

    fn wait_for_namespace(
        init: <Self::Adapter as CoreAdapter<Emitter>>::InitRes,
        namespace: &str,
    ) -> Result<(), Error> {
        futures_lite::future::block_on(init).map_err(|err| {
            sword_error! {
                code: "sword.build.socketio.adapter",
                phase: DiagnosticPhase::Build,
                target: "socketio adapter",
                title: "Failed to initialize Socket.IO namespace with the Redis adapter",
                reason: err,
                source: "RedisBackend::wait_for_namespace",
                context: {
                    "namespace" => namespace,
                },
                hints: [
                    "Ensure the namespace path is valid",
                    "Ensure Redis is reachable at the configured URL",
                ],
            }
        })
    }
}
