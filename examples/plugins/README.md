# Sword Plugins Example

Reference implementations of the `Plugin` trait. These plugins are just examples, it can be used 
but are not published as crates.

## Redis cache

The `redis.rs` registers a `RedisCache` provider backed by Redis, with a lazy connection so
the application still starts when Redis is down.

## SQLx PostgreSQL

The `sqlx_pg.rs` registers a `SqlxPostgres` provider that opens a connection pool and runs
the SQLx migrations from a configured directory.

## SQLx SQLite

The `sqlx_sqlite.rs` registers a `SqliteDatabase` provider for in-memory databases
(`path = ":memory:"`) or file-backed ones, with optional migrations.

## How to use them

These modules are meant to be copied into your own crate as a starting point. Register the
resulting plugin with `with_plugin` on the `ApplicationBuilder`. See the
[Plugins guide](https://sword-web.github.io/en/dev/fundamental-concepts/plugins/) for the
full `Plugin` trait and its registration.
