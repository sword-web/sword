use std::collections::HashSet;

use socketioxide::{ParserConfig, TransportType};

use sword_core::Error;

use crate::adapter::{ActiveBackend, AdapterBackend, SocketIo, SocketIoLayer};
use crate::config::{SocketIoParser, SocketIoServerConfig};

pub struct SocketIoServer {
    layer: SocketIoLayer,
    io: SocketIo,
}

impl SocketIoServer {
    pub fn new(config: &SocketIoServerConfig) -> Result<Self, Error> {
        let mut layer_builder = socketioxide::SocketIo::builder();

        if let Some(ack_timeout) = &config.ack_timeout {
            layer_builder = layer_builder.ack_timeout(ack_timeout.parsed);
        }

        if let Some(connect_timeout) = &config.connect_timeout {
            layer_builder = layer_builder.connect_timeout(connect_timeout.parsed);
        }

        if let Some(max_buffer_size) = &config.max_buffer_size {
            layer_builder = layer_builder.max_buffer_size(*max_buffer_size);
        }

        if let Some(max_payload) = &config.max_payload {
            layer_builder = layer_builder.max_payload(max_payload.parsed as u64);
        }

        if let Some(ping_interval) = &config.ping_interval {
            layer_builder = layer_builder.ping_interval(ping_interval.parsed);
        }

        if let Some(ping_timeout) = &config.ping_timeout {
            layer_builder = layer_builder.ping_timeout(ping_timeout.parsed);
        }

        if let Some(req_path) = &config.req_path {
            layer_builder = layer_builder.req_path(req_path.clone());
        }

        if let Some(transports) = &config.transports {
            let invalid_transports: Vec<&str> = transports
                .iter()
                .map(String::as_str)
                .filter(|t| !matches!(*t, "polling" | "websocket"))
                .collect();

            if !invalid_transports.is_empty() {
                tracing::warn!(
                    target: "sword.socketio.config",
                    invalid_transports = ?invalid_transports,
                    "Ignoring invalid socket.io transports; valid values are 'polling' and 'websocket'"
                );
            }

            let parsed_transports = transports
                .iter()
                .collect::<HashSet<_>>()
                .iter()
                .filter_map(|t| match t.as_str() {
                    "polling" => Some(TransportType::Polling),
                    "websocket" => Some(TransportType::Websocket),
                    _ => None,
                })
                .collect::<Vec<_>>();

            match parsed_transports.len() {
                1 => layer_builder = layer_builder.transports([parsed_transports[0]]),
                2 => {
                    layer_builder =
                        layer_builder.transports([parsed_transports[0], parsed_transports[1]])
                }
                _ => {}
            };
        }

        match config.parser {
            SocketIoParser::Common(_) => {
                layer_builder = layer_builder.with_parser(ParserConfig::common());
            }
            SocketIoParser::MsgPack(_) => {
                layer_builder = layer_builder.with_parser(ParserConfig::msgpack());
            }
        };

        if let Some(ws_read_buffer_size) = config.ws_read_buffer_size {
            layer_builder = layer_builder.ws_read_buffer_size(ws_read_buffer_size);
        }

        let (layer, io) = ActiveBackend::build_layer(layer_builder, config)?;

        Ok(Self { layer, io })
    }

    pub fn into_parts(self) -> (SocketIoLayer, SocketIo) {
        (self.layer, self.io)
    }
}
