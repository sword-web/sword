use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use axum_test::http::StatusCode;
use serde_json::{Value, json};

use sword::prelude::*;
use sword::web::*;

use crate::{application_builder, test_server};

pub type Store = Arc<RwLock<HashMap<&'static str, Vec<Value>>>>;

#[injectable(provider)]
pub struct Database {
    db: Store,
}

impl Database {
    pub fn new() -> Self {
        let db = Arc::new(RwLock::new(HashMap::new()));

        db.write().unwrap().insert("tasks", Vec::new());

        Self { db }
    }

    pub async fn insert(&self, table: &'static str, record: Value) {
        let mut db = self.db.write().unwrap();

        if let Some(table_data) = db.get_mut(table) {
            table_data.push(record);
        }
    }

    pub async fn get_all(&self, table: &'static str) -> Option<Vec<Value>> {
        let db = self.db.read().unwrap();

        db.get(table).cloned()
    }
}

#[injectable]
pub struct TasksService {
    repository: TaskRepository,
}

impl TasksService {
    pub async fn create(&self, task: Value) {
        self.repository.create(task).await;
    }

    pub async fn find_all(&self) -> Vec<Value> {
        self.repository.find_all().await.unwrap_or_default()
    }
}

#[injectable]
pub struct TaskRepository {
    db: Database,
}

impl TaskRepository {
    pub async fn create(&self, task: Value) {
        self.db.insert("tasks", task).await;
    }

    pub async fn find_all(&self) -> Option<Vec<Value>> {
        self.db.get_all("tasks").await
    }
}

#[controller(kind = Controller::Web, path = "/tasks")]
pub struct TasksController {
    tasks: TasksService,
}

impl TasksController {
    #[get("/")]
    async fn get_tasks(&self) -> JsonResponse {
        let data = self.tasks.find_all().await;

        JsonResponse::Ok().data(data)
    }

    #[post("/")]
    async fn create_task(&self) -> JsonResponse {
        let total_task = self.tasks.find_all().await.len();

        let task = json!({
            "id": total_task + 1,
            "title": format!("Task {}", total_task + 1),
        });

        self.tasks.create(task.clone()).await;

        JsonResponse::Created().message("Task created").data(task)
    }
}

pub struct TasksModule;

impl Module for TasksModule {
    fn register_components(components: &ComponentRegistry) {
        components.register::<TaskRepository>();
        components.register::<TasksService>();
    }

    fn register_controllers(controllers: &ControllerRegistry) {
        controllers.register::<TasksController>();
    }
}

#[tokio::test]
async fn test_get_tasks_empty() {
    let app = application_builder();
    let db = Database::new();

    let app = app
        .with_provider(db)
        .with_module::<TasksModule>()
        .build()
        .expect("application");
    let server = test_server(app);

    let response = server.get("/tasks").await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let body: JsonResponseBody = response.json();

    assert!(body.success);
    assert_eq!(body.code, 200);
    assert_eq!(body.data, Some(json!([])));
}

#[tokio::test]
async fn test_create_task() {
    let app = application_builder();
    let db = Database::new();

    let app = app
        .with_provider(db)
        .with_module::<TasksModule>()
        .build()
        .expect("application");
    let server = test_server(app);

    let response = server.post("/tasks").await;

    assert_eq!(response.status_code(), 201);

    let body: JsonResponseBody = response.json();

    assert!(body.success);
    assert_eq!(body.code, 201);
    assert_eq!(body.message.as_ref(), "Task created");

    let task = body.data.unwrap();
    assert_eq!(task["id"], 1);
    assert_eq!(task["title"], "Task 1");
}

pub trait StoreName: Injectable {
    fn name(&self) -> &'static str;
}

#[injectable(provider, implements = StoreName)]
pub struct MemoryStoreName;

impl StoreName for MemoryStoreName {
    fn name(&self) -> &'static str {
        "memory"
    }
}

#[injectable(implements = StoreName)]
pub struct ComponentStoreName;

impl StoreName for ComponentStoreName {
    fn name(&self) -> &'static str {
        "component"
    }
}

#[injectable]
pub struct ProviderStoreConsumer {
    store: Arc<dyn StoreName>,
}

#[injectable]
pub struct ComponentStoreConsumer {
    store: Arc<dyn StoreName>,
}

#[controller(kind = Controller::Web, path = "/trait-provider")]
pub struct ProviderStoreController {
    consumer: ProviderStoreConsumer,
}

impl ProviderStoreController {
    #[get("/")]
    async fn get_name(&self) -> String {
        self.consumer.store.name().to_string()
    }
}

#[controller(kind = Controller::Web, path = "/trait-component")]
pub struct ComponentStoreController {
    consumer: ComponentStoreConsumer,
}

impl ComponentStoreController {
    #[get("/")]
    async fn get_name(&self) -> String {
        self.consumer.store.name().to_string()
    }
}

struct ProviderStoreModule;

impl Module for ProviderStoreModule {
    async fn register_providers(_: &Config, providers: &ProviderRegistry) {
        providers.register(MemoryStoreName);
    }

    fn register_components(components: &ComponentRegistry) {
        components.register::<ProviderStoreConsumer>();
    }

    fn register_controllers(controllers: &ControllerRegistry) {
        controllers.register::<ProviderStoreController>();
    }
}

struct ComponentStoreModule;

impl Module for ComponentStoreModule {
    fn register_components(components: &ComponentRegistry) {
        components.register::<ComponentStoreName>();
        components.register::<ComponentStoreConsumer>();
    }

    fn register_controllers(controllers: &ControllerRegistry) {
        controllers.register::<ComponentStoreController>();
    }
}

#[tokio::test]
async fn trait_object_provider_is_injected() {
    let app = application_builder()
        .with_module::<ProviderStoreModule>()
        .build()
        .expect("application");
    let server = test_server(app);

    let response = server.get("/trait-provider").await;

    assert_eq!(response.status_code(), StatusCode::OK);
    assert_eq!(response.text(), "memory");
}

#[tokio::test]
async fn trait_object_component_is_injected() {
    let app = application_builder()
        .with_module::<ComponentStoreModule>()
        .build()
        .expect("application");
    let server = test_server(app);

    let response = server.get("/trait-component").await;

    assert_eq!(response.status_code(), StatusCode::OK);
    assert_eq!(response.text(), "component");
}

#[sword::async_trait]
pub trait AsyncStore: Injectable {
    async fn name(&self) -> &'static str;
}

#[injectable(provider, implements = AsyncStore)]
pub struct AsyncMemoryStore;

#[sword::async_trait]
impl AsyncStore for AsyncMemoryStore {
    async fn name(&self) -> &'static str {
        "async-memory"
    }
}

#[injectable]
pub struct AsyncStoreConsumer {
    store: Arc<dyn AsyncStore>,
}

#[controller(kind = Controller::Web, path = "/async-trait-store")]
pub struct AsyncStoreController {
    consumer: AsyncStoreConsumer,
}

impl AsyncStoreController {
    #[get("/")]
    async fn get_name(&self) -> String {
        self.consumer.store.name().await.to_string()
    }
}

struct AsyncStoreModule;

impl Module for AsyncStoreModule {
    async fn register_providers(_: &Config, providers: &ProviderRegistry) {
        providers.register(AsyncMemoryStore);
    }

    fn register_components(components: &ComponentRegistry) {
        components.register::<AsyncStoreConsumer>();
    }

    fn register_controllers(controllers: &ControllerRegistry) {
        controllers.register::<AsyncStoreController>();
    }
}

#[tokio::test]
async fn async_trait_object_provider_is_injected() {
    let app = application_builder()
        .with_module::<AsyncStoreModule>()
        .build()
        .expect("application");
    let server = test_server(app);

    let response = server.get("/async-trait-store").await;

    assert_eq!(response.status_code(), StatusCode::OK);
    assert_eq!(response.text(), "async-memory");
}
