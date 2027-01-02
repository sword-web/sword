# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.0](https://github.com/sword-web/sword/compare/sword-macros-v0.7.0...sword-macros-v0.8.0) - 2027-01-02

### Added

- *(di)* support dynamic dispatch
- *(plugins)* rename example, add README and exclude from release
- *(web)* add scalar-ui feature to serve OpenAPI specs with Scalar
- add plugin system and optional configs
- *(main)* return ExitCode and report once
- *(events)* added generic types check for event macro
- *(events)* handle both empty and invalid chars from event macro
- *(events)* implement NATS transport with queue groups
- prepare sword-events and its macros to NATs
- added events-nats feature flag
- *(jobs)* handlers auto-registering and runtime initialization
- *(errors)* derive tracing level from status code
- *(web)* added sse support for web controllers
- *(events)* rework EventHandler API and fix CMetaStack
- added in memory event handler with tokio mpsc
- add interpolated message support in #[http_error] and #[grpc_error]
- add InjectableTrait for trait-object DI and #[contract] macro
- auto-wrap handler return values with Result<T, JsonResponse>
- auto-register compression/cors layers via SwordLayerRegistrar
- *(runtime)* support tokio runtime config from application metadata
- add Axum-style extractors with fixed State and returns macro
- :label: added multi lib validation system with `garde` and `validator`
- :sparkles: added project related markdown files (contributing, roadmap)
- :ambulance: use http body util to check body size limit
- :zap: better multipart handling with body limit and mime type allow list
- add hot reloading support
- :art: stable multipart abstraction api
- added body limit and content type check

### Fixed

- *(macros)* restore out-of-order expansion guards
- *(macros)* add stable locations to grpc, events and jobs
- *(macros)* add stable locations to generated diagnostics
- *(di)* resolve component locations on stable
- *(events)* apply clippy idiomatic code suggestions
- *(events)* handle wildcards with &dyn Event
- *(sword-macros)* compile with no controller features enabled
- *(release)* per-crate READMEs, inherited MIT license, publish=false for unpublished crates
- remove multiple pieces of dead code
- *(events)* gate EventSourceKind behind event-handlers feature
- expansion ordering with 'CmetaStack'
- *(macros)* allow dead_code in cmeta.rs
- *(config)* align tracing keys and improve startup diagnostics
- *(runtime)* parse runtime in macro
- error in layer and interceptor chain
- align clippy checks with feature matrices
- added fatal log display when tracing is disabled
- :memo: remove hot-reload features to publish into crates.io
- :ambulance: examples update and others
- :art: optional query support and validated query now is also optional

### Other

- *(readme)* fix Redis adapter feature entry
- added socketio-adapter-redis feature
- *(socketio)* abstract adapter backend
- *(readme)* declare the MSRV
- release v0.7.0
- *(grpc)* [**breaking**] rename the controller service key to server
- Update README.md
- *(web)* use scalar_api_reference router and update docs paths
- *(readme)* document the web-* features
- *(toml)* format workspace and add CI checks
- release v0.6.1
- update the example list and feature names
- release v0.6.0
- *(events)* [**breaking**] rename source to transport
- *(imports)* group by std, extern, sword and crate
- *(api)* [**breaking**] reorganize public, prelude and internal visibility
- *(validation)* update README.md
- apply some clippy and nursery fixes
- *(diagnostics)* remove repeated text from reports
- *(diagnostics)* migrate facade and remove the legacy macro
- *(socketio)* migrate generated handler diagnostics
- *(jobs)* migrate generated job diagnostics
- *(events)* migrate generated event diagnostics
- *(grpc)* migrate generated grpc diagnostics
- *(web)* migrate generated web diagnostics
- *(macros)* make config registration fallible
- document application and sub-features in README
- [**breaking**] assemble the events engine and rename controller kinds
- *(events)* [**breaking**] make transports pluggable
- *(events)* [**breaking**] rename handle macro to subscribe
- release v0.5.0
- unify crate metadata and README
- *(macros)* replace sword-macros with the rewritten crate
- release v0.4.1
- *(deps)* bump syn from 2.0.118 to 3.0.3
- release v0.3.1
- *(web)* use EventStream trait instead of SseResult alias
- release v0.3.0
- update nested if let syntax to new standard
- remove #[contract] macro and trait-object DI bindings
- remove 'async_trait' from public reexport and update docs
- remove  from public reexport and update docs
- *(socketio)* reduce Arc clones in connection handler + fix(interceptor): add missing HasDeps
- *(socketio)* flatten SocketRef into SocketContext and add SocketKind enum
- remove runtime configuration with toml
- change some display config behaviors
- *(errors)* improve error handling macros
- *(errors)* improve error handling macros
- *(config)* separate engine settings from application
- *(features)* align reflection and crate feature flags
- reorganize sword into internal crates and split tests by controller type
- Revise README with updated features and remove 'Coming Soon'
- *(docs)* update workflow and align project docs
- rename web result aliases
- reorganize application engines and simplify startup config output
- rename examples and align docs with controllers
- rename web runtime and controllers adapter
- release v0.2.1
- update README.md and CHANGELOG.md
- update .md files
- remove cookies feature flag
- update `.md` files including new release features
- :fire: use of Arc<T> to inject dependencies without cloning them
- Update README with active development notice
- Revise README formatting and content
- update README.md
- :art: added changelog and readme file update
- Merge branch 'main' into dev
- Update README.md
- Update README.md
- Update README.md
- Update README.md

## [0.7.0](https://github.com/sword-web/sword/compare/sword-macros-v0.6.1...sword-macros-v0.7.0) - 2026-11-29

### Added

- *(plugins)* rename example, add README and exclude from release
- *(web)* add scalar-ui feature to serve OpenAPI specs with Scalar
- add plugin system and optional configs

### Other

- *(grpc)* [**breaking**] rename the controller service key to server
- Update README.md
- *(web)* use scalar_api_reference router and update docs paths
- *(readme)* document the web-* features
- *(toml)* format workspace and add CI checks

## [0.6.1](https://github.com/sword-web/sword/compare/sword-macros-v0.6.0...sword-macros-v0.6.1) - 2026-11-15

### Other

- update the example list and feature names

## [0.6.0](https://github.com/sword-web/sword/compare/sword-macros-v0.5.0...sword-macros-v0.6.0) - 2026-11-13

### Added

- *(main)* return ExitCode and report once
- *(events)* added generic types check for event macro
- *(events)* handle both empty and invalid chars from event macro
- *(events)* implement NATS transport with queue groups
- prepare sword-events and its macros to NATs
- added events-nats feature flag

### Fixed

- *(macros)* add stable locations to grpc, events and jobs
- *(macros)* add stable locations to generated diagnostics
- *(di)* resolve component locations on stable
- *(events)* apply clippy idiomatic code suggestions
- *(events)* handle wildcards with &dyn Event

### Other

- *(events)* [**breaking**] rename source to transport
- *(imports)* group by std, extern, sword and crate
- *(api)* [**breaking**] reorganize public, prelude and internal visibility
- *(validation)* update README.md
- apply some clippy and nursery fixes
- *(diagnostics)* remove repeated text from reports
- *(diagnostics)* migrate facade and remove the legacy macro
- *(socketio)* migrate generated handler diagnostics
- *(jobs)* migrate generated job diagnostics
- *(events)* migrate generated event diagnostics
- *(grpc)* migrate generated grpc diagnostics
- *(web)* migrate generated web diagnostics
- *(macros)* make config registration fallible
- document application and sub-features in README
- [**breaking**] assemble the events engine and rename controller kinds
- *(events)* [**breaking**] make transports pluggable
- *(events)* [**breaking**] rename handle macro to subscribe

## [0.5.0](https://github.com/sword-web/sword/compare/sword-macros-v0.4.1...sword-macros-v0.5.0) - 2026-10-13

### Added

- *(jobs)* handlers auto-registering and runtime initialization
- *(errors)* derive tracing level from status code

### Other

- unify crate metadata and README
- *(macros)* replace sword-macros with the rewritten crate

## [0.4.1](https://github.com/sword-web/sword/compare/sword-macros-v0.4.0...sword-macros-v0.4.1) - 2026-09-06

### Other

- *(deps)* bump syn from 2.0.118 to 3.0.3

## [0.4.0](https://github.com/sword-web/sword/compare/sword-macros-v0.3.0...sword-macros-v0.4.0) - 2026-08-10

### Added

- *(web)* added sse support for web controllers

### Other

- *(web)* use EventStream trait instead of SseResult alias
- release v0.3.0

## [0.3.0](https://github.com/sword-web/sword/compare/sword-macros-v0.2.1...sword-macros-v0.3.0) - 2026-08-03

### Added

- *(events)* rework EventHandler API and fix CMetaStack
- added in memory event handler with tokio mpsc
- add interpolated message support in #[http_error] and #[grpc_error]
- add InjectableTrait for trait-object DI and #[contract] macro
- auto-wrap handler return values with Result<T, JsonResponse>
- auto-register compression/cors layers via SwordLayerRegistrar
- *(runtime)* support tokio runtime config from application metadata

### Fixed

- *(sword-macros)* compile with no controller features enabled
- *(release)* per-crate READMEs, inherited MIT license, publish=false for unpublished crates
- remove multiple pieces of dead code
- *(events)* gate EventSourceKind behind event-handlers feature
- expansion ordering with 'CmetaStack'
- *(macros)* allow dead_code in cmeta.rs
- *(config)* align tracing keys and improve startup diagnostics
- *(runtime)* parse runtime in macro
- error in layer and interceptor chain
- align clippy checks with feature matrices
- added fatal log display when tracing is disabled

### Other

- update nested if let syntax to new standard
- remove #[contract] macro and trait-object DI bindings
- remove 'async_trait' from public reexport and update docs
- remove  from public reexport and update docs
- *(socketio)* reduce Arc clones in connection handler + fix(interceptor): add missing HasDeps
- *(socketio)* flatten SocketRef into SocketContext and add SocketKind enum
- remove runtime configuration with toml
- change some display config behaviors
- *(errors)* improve error handling macros
- *(errors)* improve error handling macros
- *(config)* separate engine settings from application
- *(features)* align reflection and crate feature flags
- reorganize sword into internal crates and split tests by controller type
