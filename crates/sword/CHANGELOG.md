# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.0](https://github.com/sword-web/sword/compare/sword-v0.7.0...sword-v0.8.0) - 2027-01-02

### Added

- *(di)* re-export async_trait
- *(di)* support dynamic dispatch
- *(socketio)* add opt-in Redis adapter
- *(plugins)* rename example, add README and exclude from release
- *(web)* add scalar-ui feature to serve OpenAPI specs with Scalar
- add plugin system and optional configs
- *(config)* validate sections before startup
- *(config)* apply the diagnostics mode from application config
- *(diagnostic)* add diagnostic model and renderer
- added events-nats feature flag
- *(jobs)* handlers auto-registering and runtime initialization
- *(jobs)* build base sword-job crate with register functions
- *(config)* load per-environment config files
- *(grpc)* add GrpcStatus builder for richer gRPC errors
- *(events)* rework EventHandler API and fix CMetaStack
- added in memory event handler with tokio mpsc
- add InjectableTrait for trait-object DI and #[contract] macro
- auto-register compression/cors layers via SwordLayerRegistrar
- add OpenAPI/Swagger UI support with multi-spec configuration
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

- *(web)* use axum fallbacks for router errors
- *(di)* resolve component locations on stable
- *(release)* per-crate READMEs, inherited MIT license, publish=false for unpublished crates
- remove multiple pieces of dead code
- expansion ordering with 'CmetaStack'
- *(events)* always create EventPublisher before build_all() so DI resolves it
- *(runtime)* parse runtime in macro
- error in layer and interceptor chain
- align clippy checks with feature matrices
- :memo: remove hot-reload features to publish into crates.io
- :ambulance: examples update and others
- :art: optional query support and validated query now is also optional

### Other

- *(readme)* fix Redis adapter feature entry
- added socketio-adapter-redis feature
- *(readme)* declare the MSRV
- release v0.7.0
- Update README.md
- *(web)* use scalar_api_reference router and update docs paths
- *(readme)* document the web-* features
- *(toml)* format workspace and add CI checks
- *(web)* [**breaking**] replace the layer stack with router access
- *(web)* [**breaking**] remove `LayerStack` component
- *(layers)* [**breaking**] move every layer into its engine
- release v0.6.1
- update the example list and feature names
- *(runtime)* move layer and engine registration logs to debug
- release v0.6.0
- *(errors)* inline runtime sword_error diagnostics
- *(imports)* group by std, extern, sword and crate
- *(api)* [**breaking**] reorganize public, prelude and internal visibility
- *(validation)* update README.md
- *(validation)* [**breaking**] rename feature-flags across sword crates
- *(runtime)* remove graceful shutdown
- *(diagnostics)* remove repeated text from reports
- *(diagnostics)* migrate facade and remove the legacy macro
- *(events)* migrate generated event diagnostics
- *(macros)* make config registration fallible
- *(core)* return interceptor build failures
- *(events)* validate the events section
- *(grpc)* validate the grpc section
- *(web)* validate the web section and make extensions fallible
- *(layers)* validate the tracing section
- *(jobs)* return diagnostics from run
- *(events)* return diagnostics from run
- *(grpc)* return diagnostics from run
- *(web)* return diagnostics from run
- *(runtime)* run engines as fallible tasks
- *(runtime)* make router fallible
- document application and sub-features in README
- [**breaking**] assemble the events engine and rename controller kinds
- *(events)* [**breaking**] make transports pluggable
- *(grpc)* cover client injection and end-to-end call
- release v0.5.0
- unify crate metadata and README
- *(runtime)* unify engine orchestration
- *(macros)* replace sword-macros with the rewritten crate
- translate code comments to english
- *(events)* move event init into EventApplicationRuntime
- release v0.4.1
- release v0.3.1
- *(deps)* bump safe and low-risk dependencies
- release v0.3.0
- remove #[contract] macro and trait-object DI bindings
- remove  from public reexport and update docs
- remove runtime configuration with toml
- improve ApplicationBuilder process
- change some display config behaviors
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

## [0.7.0](https://github.com/sword-web/sword/compare/sword-v0.6.1...sword-v0.7.0) - 2026-11-29

### Added

- *(plugins)* rename example, add README and exclude from release
- *(web)* add scalar-ui feature to serve OpenAPI specs with Scalar
- add plugin system and optional configs

### Fixed

- *(web)* use axum fallbacks for router errors

### Other

- Update README.md
- *(web)* use scalar_api_reference router and update docs paths
- *(readme)* document the web-* features
- *(toml)* format workspace and add CI checks
- *(web)* [**breaking**] replace the layer stack with router access
- *(web)* [**breaking**] remove `LayerStack` component
- *(layers)* [**breaking**] move every layer into its engine

## [0.6.1](https://github.com/sword-web/sword/compare/sword-v0.6.0...sword-v0.6.1) - 2026-11-15

### Other

- update the example list and feature names
- *(runtime)* move layer and engine registration logs to debug

## [0.6.0](https://github.com/sword-web/sword/compare/sword-v0.5.0...sword-v0.6.0) - 2026-11-13

### Added

- *(config)* validate sections before startup
- *(config)* apply the diagnostics mode from application config
- *(diagnostic)* add diagnostic model and renderer
- added events-nats feature flag

### Fixed

- *(di)* resolve component locations on stable

### Other

- *(errors)* inline runtime sword_error diagnostics
- *(imports)* group by std, extern, sword and crate
- *(api)* [**breaking**] reorganize public, prelude and internal visibility
- *(validation)* update README.md
- *(validation)* [**breaking**] rename feature-flags across sword crates
- *(runtime)* remove graceful shutdown
- *(diagnostics)* remove repeated text from reports
- *(diagnostics)* migrate facade and remove the legacy macro
- *(events)* migrate generated event diagnostics
- *(macros)* make config registration fallible
- *(core)* return interceptor build failures
- *(events)* validate the events section
- *(grpc)* validate the grpc section
- *(web)* validate the web section and make extensions fallible
- *(layers)* validate the tracing section
- *(jobs)* return diagnostics from run
- *(events)* return diagnostics from run
- *(grpc)* return diagnostics from run
- *(web)* return diagnostics from run
- *(runtime)* run engines as fallible tasks
- *(runtime)* make router fallible
- document application and sub-features in README
- [**breaking**] assemble the events engine and rename controller kinds
- *(events)* [**breaking**] make transports pluggable
- *(grpc)* cover client injection and end-to-end call

## [0.5.0](https://github.com/sword-web/sword/compare/sword-v0.4.1...sword-v0.5.0) - 2026-10-13

### Added

- *(jobs)* handlers auto-registering and runtime initialization
- *(jobs)* build base sword-job crate with register functions

### Other

- unify crate metadata and README
- *(runtime)* unify engine orchestration
- *(macros)* replace sword-macros with the rewritten crate
- translate code comments to english
- *(events)* move event init into EventApplicationRuntime

## [0.4.1](https://github.com/sword-web/sword/compare/sword-v0.4.0...sword-v0.4.1) - 2026-09-06

### Added

- *(config)* load per-environment config files

## [0.4.0](https://github.com/sword-web/sword/compare/sword-v0.3.0...sword-v0.4.0) - 2026-08-10

### Added

- *(grpc)* add GrpcStatus builder for richer gRPC errors

### Other

- *(deps)* bump safe and low-risk dependencies

## [0.3.0](https://github.com/sword-web/sword/compare/sword-v0.2.1...sword-v0.3.0) - 2026-08-03

### Added

- *(events)* rework EventHandler API and fix CMetaStack
- added in memory event handler with tokio mpsc
- add InjectableTrait for trait-object DI and #[contract] macro
- auto-register compression/cors layers via SwordLayerRegistrar
- add OpenAPI/Swagger UI support with multi-spec configuration
- *(runtime)* support tokio runtime config from application metadata

### Fixed

- *(release)* per-crate READMEs, inherited MIT license, publish=false for unpublished crates
- remove multiple pieces of dead code
- expansion ordering with 'CmetaStack'
- *(events)* always create EventPublisher before build_all() so DI resolves it
- *(runtime)* parse runtime in macro
- error in layer and interceptor chain
- align clippy checks with feature matrices

### Other

- remove #[contract] macro and trait-object DI bindings
- remove  from public reexport and update docs
- remove runtime configuration with toml
- improve ApplicationBuilder process
- *(errors)* improve error handling macros
- *(config)* separate engine settings from application
- *(features)* align reflection and crate feature flags
- reorganize sword into internal crates and split tests by controller type
