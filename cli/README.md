# sword-cli

Command line interface for creating and managing Sword projects.

## Install

```bash
cargo install --path cli
```

## Usage

```bash
sword new my-app --kind web
sword generate module users
sword generate controller users admin
sword generate component users hasher
sword generate provider users database
```

`sword new` asks for the application type when `--kind` is omitted. `--yes` uses the defaults and `--no-git` skips the repository.

`sword generate` works inside a project created by `sword new`. The module command creates the entity, repository, service and controller of a resource and registers them. The other commands add a single piece to an existing module.

Generated projects depend on the Sword version this CLI ships with.
