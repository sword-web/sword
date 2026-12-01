use std::fs;

use assert_cmd::Command;
use tempfile::tempdir;

fn sword() -> Command {
    Command::cargo_bin("sword").expect("the sword binary builds")
}

fn create_project(dir: &std::path::Path, kind: &str) {
    sword()
        .current_dir(dir)
        .args(["new", "demo", "--kind", kind, "--yes", "--no-git"])
        .assert()
        .success();
}

fn generate(dir: &std::path::Path, args: &[&str]) {
    let mut command = sword();
    command.current_dir(dir.join("demo")).args(args);
    command.assert().success();
}

#[test]
fn new_creates_a_flat_project() {
    let dir = tempdir().unwrap();

    create_project(dir.path(), "web");

    assert!(dir.path().join("demo/Cargo.toml").is_file());
    assert!(dir.path().join("demo/src/main.rs").is_file());
    assert!(dir.path().join("demo/src/controller.rs").is_file());
    assert!(dir.path().join("demo/config/config.toml").is_file());
    assert!(dir.path().join("demo/.gitignore").is_file());
}

#[test]
fn new_with_a_module_creates_the_scaffold() {
    let dir = tempdir().unwrap();

    sword()
        .current_dir(dir.path())
        .args([
            "new", "demo", "--kind", "web", "--module", "users", "--yes", "--no-git",
        ])
        .assert()
        .success();

    for file in [
        "mod.rs",
        "entity.rs",
        "repository.rs",
        "service.rs",
        "controller.rs",
    ] {
        assert!(dir.path().join("demo/src/users").join(file).is_file());
    }

    let main = fs::read_to_string(dir.path().join("demo/src/main.rs")).unwrap();

    assert!(main.contains("mod users;"));
    assert!(main.contains(".with_module::<users::UsersModule>()"));
}

#[test]
fn generate_module_creates_the_layers_and_wires_them() {
    let dir = tempdir().unwrap();

    create_project(dir.path(), "web");
    generate(dir.path(), &["generate", "module", "users", "--yes"]);

    for file in [
        "mod.rs",
        "entity.rs",
        "repository.rs",
        "service.rs",
        "controller.rs",
    ] {
        assert!(dir.path().join("demo/src/users").join(file).is_file());
    }

    let main = fs::read_to_string(dir.path().join("demo/src/main.rs")).unwrap();

    assert!(main.contains("mod users;"));
    assert!(main.contains(".with_module::<users::UsersModule>()"));
}

#[test]
fn generate_adds_a_controller_to_an_existing_module() {
    let dir = tempdir().unwrap();

    create_project(dir.path(), "web");
    generate(dir.path(), &["generate", "module", "users", "--yes"]);
    generate(
        dir.path(),
        &["generate", "controller", "users", "admin", "--yes"],
    );

    assert!(dir.path().join("demo/src/users/admin.rs").is_file());

    let module = fs::read_to_string(dir.path().join("demo/src/users/mod.rs")).unwrap();

    assert!(module.contains("mod admin;"));
    assert!(module.contains("use self::admin::AdminController;"));
    assert!(module.contains("controllers.register::<AdminController>();"));
}

#[test]
fn generate_provider_uses_the_arguments() {
    let dir = tempdir().unwrap();

    create_project(dir.path(), "web");
    generate(dir.path(), &["generate", "module", "users", "--yes"]);
    generate(dir.path(), &["generate", "provider", "users", "database"]);

    let module = fs::read_to_string(dir.path().join("demo/src/users/mod.rs")).unwrap();

    assert!(
        module
            .contains("async fn register_providers(config: &Config, providers: &ProviderRegistry)")
    );
    assert!(module.contains("pub use self::database::{Database, DatabaseConfig};"));
    assert!(
        module.contains("providers.register(Database::new(config.expect::<DatabaseConfig>()));")
    );
}

#[test]
fn generate_module_wires_errors_and_dependencies() {
    let dir = tempdir().unwrap();

    create_project(dir.path(), "web");
    generate(dir.path(), &["generate", "module", "users", "--yes"]);

    let shared = fs::read_to_string(dir.path().join("demo/src/shared/errors.rs")).unwrap();
    assert!(shared.contains("Users(#[from] crate::users::UsersError)"));

    let module = fs::read_to_string(dir.path().join("demo/src/users/mod.rs")).unwrap();
    assert!(module.contains("mod errors;"));
    assert!(module.contains("pub use self::errors::UsersError;"));

    let service = fs::read_to_string(dir.path().join("demo/src/users/service.rs")).unwrap();
    assert!(service.contains("repository: Arc<UsersRepository>"));
    assert!(service.contains("AppResult<Vec<User>>"));

    let controller = fs::read_to_string(dir.path().join("demo/src/users/controller.rs")).unwrap();
    assert!(controller.contains("service: Arc<UsersService>"));
}

#[test]
fn new_events_has_a_shared_module_without_errors() {
    let dir = tempdir().unwrap();

    create_project(dir.path(), "events");

    assert!(dir.path().join("demo/src/shared/mod.rs").is_file());
    assert!(!dir.path().join("demo/src/shared/errors.rs").exists());
}

#[test]
fn generate_rejects_an_unknown_module() {
    let dir = tempdir().unwrap();

    create_project(dir.path(), "web");

    sword()
        .current_dir(dir.path().join("demo"))
        .args(["generate", "component", "users", "hasher"])
        .assert()
        .failure();
}
