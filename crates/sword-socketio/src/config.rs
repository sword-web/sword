use std::str::FromStr;

use serde::{Deserialize, Serialize};
use socketioxide_core::{
    Value,
    parser::{Parse, ParserError},
};
use socketioxide_parser_common::CommonParser;
use socketioxide_parser_msgpack::MsgPackParser;

use sword_core::DisplayConfig;
use sword_core::{
    ByteConfig, ConfigCheck, ConfigItem, ConfigProblem, ConfigRegistrar, TimeConfig,
    inventory_submit,
};

use crate::adapter::SocketIoAdapterConfig;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "kebab-case")]
pub struct SocketIoServerConfig {
    /// The amount of time the server will wait for an acknowledgement
    /// from the client before closing the connection.
    ///
    /// Defaults to 5 seconds.
    pub ack_timeout: Option<TimeConfig>,

    /// The amount of time before disconnecting a client that has not
    /// successfully joined a namespace.
    ///
    /// Defaults to 45 seconds.
    pub connect_timeout: Option<TimeConfig>,

    /// The maximum number of packets that can be buffered per connection
    /// before being emitted to the client. If the buffer if full the emit()
    /// method will return an error.
    ///
    /// Defaults to 128 packets.
    pub max_buffer_size: Option<usize>,

    /// The maximum size of a payload in bytes. If a payload is bigger than
    /// this value the emit() method will return an error.
    ///
    /// Defaults to 100 kb.
    pub max_payload: Option<ByteConfig>,

    /// The interval at which the server will send a ping packet to the client.
    /// Defaults to 25 seconds.
    pub ping_interval: Option<TimeConfig>,

    /// The amount of time the server will wait for a ping response from the
    /// client before closing the connection.
    ///
    /// Defaults to 20 seconds.
    pub ping_timeout: Option<TimeConfig>,

    /// The path to listen for socket.io requests on.
    /// Defaults to "/socket.io".
    pub req_path: Option<String>,

    /// The transports to allow for connections.
    /// Valid options are "polling" and "websocket".
    pub transports: Option<Vec<String>>,

    #[serde(default)]
    /// The parser to use for encoding and decoding messages.
    /// Valid options are "common" and "msgpack".
    pub parser: SocketIoParser,

    /// The size of the read buffer for the websocket transport.
    /// You can tweak this value depending on your use case.
    ///
    /// Defaults to 4KiB.
    ///
    /// Setting it to a higher value will improve performance on heavy read scenarios
    /// but will consume more memory.
    pub ws_read_buffer_size: Option<usize>,

    /// The external adapter configuration.
    pub adapter: SocketIoAdapterConfig,
}

#[derive(Debug, Clone, Copy)]
pub enum SocketIoParser {
    Common(CommonParser),
    MsgPack(MsgPackParser),
}

impl Default for SocketIoParser {
    fn default() -> Self {
        SocketIoParser::Common(CommonParser)
    }
}

impl FromStr for SocketIoParser {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "common" => Ok(SocketIoParser::Common(CommonParser)),
            "msgpack" => Ok(SocketIoParser::MsgPack(MsgPackParser)),
            _ => Err(format!("invalid Socket.IO parser: {s}")),
        }
    }
}

impl SocketIoParser {
    pub fn decode_value<'de, T: serde::Deserialize<'de>>(
        self,
        value: &'de mut Value,
        with_event: bool,
    ) -> Result<T, ParserError> {
        match self {
            SocketIoParser::Common(parser) => parser.decode_value(value, with_event),
            SocketIoParser::MsgPack(parser) => parser.decode_value(value, with_event),
        }
    }

    pub fn decode_default<'de, T: serde::Deserialize<'de>>(
        self,
        value: Option<&'de Value>,
    ) -> Result<T, ParserError> {
        match self {
            SocketIoParser::Common(parser) => parser.decode_default(value),
            SocketIoParser::MsgPack(parser) => parser.decode_default(value),
        }
    }
}

impl std::fmt::Display for SocketIoParser {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SocketIoParser::Common(_) => write!(f, "common"),
            SocketIoParser::MsgPack(_) => write!(f, "msgpack"),
        }
    }
}

impl Serialize for SocketIoParser {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for SocketIoParser {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        SocketIoParser::from_str(&s).map_err(serde::de::Error::custom)
    }
}

impl ConfigItem for SocketIoServerConfig {
    fn key() -> &'static str {
        "socketio"
    }
}

impl ConfigCheck for SocketIoServerConfig {
    const SECTION: &'static str = "socketio";
    const CODE: &'static str = "sword.build.socketio";

    fn check(&self) -> Result<(), Vec<ConfigProblem>> {
        let mut problems = Vec::new();

        if self.max_buffer_size == Some(0) {
            problems.push(
                ConfigProblem::new(
                    "max-buffer-size",
                    "`max-buffer-size` must be greater than 0",
                )
                .with_hint("Remove the key to use its default, or set a positive number"),
            );
        }

        if self.ws_read_buffer_size == Some(0) {
            problems.push(
                ConfigProblem::new(
                    "ws-read-buffer-size",
                    "`ws-read-buffer-size` must be greater than 0",
                )
                .with_hint("Remove the key to use its default, or set a positive number"),
            );
        }

        self.adapter.check(&mut problems);

        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems)
        }
    }
}

inventory_submit! {[
    ConfigRegistrar::new(|state, config| {
        state.insert(config.get_or_default::<SocketIoServerConfig>());

        Ok(())
    })
]}

impl DisplayConfig for SocketIoServerConfig {
    fn display(&self) {
        let adapter = self.adapter.name();

        tracing::debug!(
            target: "sword.socketio.config",
            adapter,
            ack_timeout = ?self.ack_timeout,
            connect_timeout = ?self.connect_timeout,
            max_buffer_size = ?self.max_buffer_size,
            max_payload = ?self.max_payload,
            ping_interval = ?self.ping_interval,
            ping_timeout = ?self.ping_timeout,
            req_path = ?self.req_path,
            "Socket.IO server configuration",
        );
    }
}
