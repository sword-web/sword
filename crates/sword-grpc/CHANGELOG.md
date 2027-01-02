# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.0](https://github.com/sword-web/sword/compare/sword-grpc-v0.7.0...sword-grpc-v0.8.0) - 2027-01-02

### Other

- *(readme)* fix Redis adapter feature entry
- added socketio-adapter-redis feature
- *(readme)* declare the MSRV

## [0.7.0](https://github.com/sword-web/sword/compare/sword-grpc-v0.6.1...sword-grpc-v0.7.0) - 2026-11-29

### Added

- *(plugins)* rename example, add README and exclude from release
- *(web)* add scalar-ui feature to serve OpenAPI specs with Scalar

### Other

- Update README.md
- *(web)* use scalar_api_reference router and update docs paths
- *(readme)* document the web-* features
- *(toml)* format workspace and add CI checks
- *(layers)* [**breaking**] move every layer into its engine

## [0.6.1](https://github.com/sword-web/sword/compare/sword-grpc-v0.6.0...sword-grpc-v0.6.1) - 2026-11-15

### Other

- update the example list and feature names

## [0.6.0](https://github.com/sword-web/sword/compare/sword-grpc-v0.5.0...sword-grpc-v0.6.0) - 2026-11-13

### Added

- *(config)* validate sections before startup
- *(grpc)* add injectable gRPC clients

### Other

- *(imports)* group by std, extern, sword and crate
- *(api)* [**breaking**] reorganize public, prelude and internal visibility
- *(web,grpc)* [**breaking**] improve access-log timing and request URI access
- *(grpc)* cut allocations in the access logger
- *(validation)* update README.md
- *(runtime)* remove graceful shutdown
- *(diagnostics)* remove repeated text from reports
- *(diagnostics)* migrate facade and remove the legacy macro
- *(grpc)* migrate generated grpc diagnostics
- *(macros)* make config registration fallible
- *(grpc)* validate the grpc section
- *(grpc)* return diagnostics from run
- document application and sub-features in README

## [0.5.0](https://github.com/sword-web/sword/compare/sword-grpc-v0.4.1...sword-grpc-v0.5.0) - 2026-10-13

### Added

- *(errors)* derive tracing level from status code
- *(grpc)* addded request-id layer for sword-grpc requests
- *(grpc)* add configurable grpc access logger

### Other

- unify crate metadata and README
- *(runtime)* unify engine orchestration
- *(macros)* replace sword-macros with the rewritten crate
- *(grpc)* document gRPC startup flow and resolve reflection service registry

## [0.4.0](https://github.com/sword-web/sword/compare/sword-grpc-v0.3.0...sword-grpc-v0.4.0) - 2026-08-10

### Added

- *(grpc)* add GrpcStatus builder for richer gRPC errors
