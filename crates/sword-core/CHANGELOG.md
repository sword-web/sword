# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.0](https://github.com/sword-web/sword/compare/sword-core-v0.7.0...sword-core-v0.8.0) - 2027-01-02

### Added

- *(di)* support dynamic dispatch
- *(plugins)* rename example, add README and exclude from release
- *(web)* add scalar-ui feature to serve OpenAPI specs with Scalar
- add plugin system and optional configs
- *(config)* validate sections before startup
- *(config)* apply the diagnostics mode from application config
- *(config)* add config validation primitives
- *(diagnostic)* add diagnostic model and renderer
- *(grpc)* add injectable gRPC clients
- *(jobs)* handlers auto-registering and runtime initialization
- *(jobs)* build base sword-job crate with register functions
- *(events)* rework EventHandler API and fix CMetaStack
- added in memory event handler with tokio mpsc
- add InjectableTrait for trait-object DI and #[contract] macro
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

- *(di)* resolve component locations on stable
- *(release)* per-crate READMEs, inherited MIT license, publish=false for unpublished crates
- remove multiple pieces of dead code
- *(config)* align tracing keys and improve startup diagnostics
- error in layer and interceptor chain
- added fatal log display when tracing is disabled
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
- release v0.6.0
- *(imports)* group by std, extern, sword and crate
- *(api)* [**breaking**] reorganize public, prelude and internal visibility
- *(core)* format dependency type name only on lookup failure
- *(validation)* update README.md
- apply some clippy and nursery fixes
- *(runtime)* remove graceful shutdown
- *(diagnostics)* use a middle dot in the report header
- *(diagnostics)* remove repeated text from reports
- *(diagnostic)* inline reporting and use miette's layout
- *(diagnostics)* drop the catalog reference
- *(diagnostics)* migrate facade and remove the legacy macro
- *(macros)* make config registration fallible
- *(core)* return interceptor build failures
- *(layers)* validate the tracing section
- document application and sub-features in README
- [**breaking**] assemble the events engine and rename controller kinds
- release v0.5.0
- unify crate metadata and README
- *(runtime)* unify engine orchestration
- translate code comments to english
- *(events)* move event init into EventApplicationRuntime
- release v0.3.1
- added #[doc(hidden)] for some internal methods
- remove #[contract] macro and trait-object DI bindings
- replace axum_responses with local response module and fix config deserialization
- fix backtick code ref
- *(web)* add extension context lifecycle
- change some display config behaviors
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

## [0.7.0](https://github.com/sword-web/sword/compare/sword-core-v0.6.1...sword-core-v0.7.0) - 2026-11-29

### Added

- *(plugins)* rename example, add README and exclude from release
- *(web)* add scalar-ui feature to serve OpenAPI specs with Scalar
- add plugin system and optional configs

### Other

- Update README.md
- *(web)* use scalar_api_reference router and update docs paths
- *(readme)* document the web-* features
- *(toml)* format workspace and add CI checks
- *(web)* [**breaking**] replace the layer stack with router access
- *(web)* [**breaking**] remove `LayerStack` component
- *(layers)* [**breaking**] move every layer into its engine

## [0.6.1](https://github.com/sword-web/sword/compare/sword-core-v0.6.0...sword-core-v0.6.1) - 2026-11-15

### Other

- update the example list and feature names

## [0.6.0](https://github.com/sword-web/sword/compare/sword-core-v0.5.0...sword-core-v0.6.0) - 2026-11-13

### Added

- *(config)* validate sections before startup
- *(config)* apply the diagnostics mode from application config
- *(config)* add config validation primitives
- *(diagnostic)* add diagnostic model and renderer
- *(grpc)* add injectable gRPC clients

### Fixed

- *(di)* resolve component locations on stable

### Other

- *(imports)* group by std, extern, sword and crate
- *(api)* [**breaking**] reorganize public, prelude and internal visibility
- *(core)* format dependency type name only on lookup failure
- *(validation)* update README.md
- apply some clippy and nursery fixes
- *(runtime)* remove graceful shutdown
- *(diagnostics)* use a middle dot in the report header
- *(diagnostics)* remove repeated text from reports
- *(diagnostic)* inline reporting and use miette's layout
- *(diagnostics)* drop the catalog reference
- *(diagnostics)* migrate facade and remove the legacy macro
- *(macros)* make config registration fallible
- *(core)* return interceptor build failures
- *(layers)* validate the tracing section
- document application and sub-features in README
- [**breaking**] assemble the events engine and rename controller kinds

## [0.5.0](https://github.com/sword-web/sword/compare/sword-core-v0.4.1...sword-core-v0.5.0) - 2026-10-13

### Added

- *(jobs)* handlers auto-registering and runtime initialization
- *(jobs)* build base sword-job crate with register functions

### Other

- unify crate metadata and README
- *(runtime)* unify engine orchestration
- translate code comments to english
- *(events)* move event init into EventApplicationRuntime
