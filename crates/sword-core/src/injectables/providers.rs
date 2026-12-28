use std::{any::Any, any::TypeId, collections::HashMap, sync::Arc};

use super::AnyInjectable;
use crate::RwMap;

/// Marker trait for pre-instantiated dependencies (providers).
///
/// Providers are dependencies that have been pre-constructed and registered
/// into the State. Unlike Components which are built from their dependencies,
/// Providers are already complete instances that only need to be retrieved
/// from the State.
///
/// Providers are injected as `Arc<T>` (via `State::borrow`), so they do not
/// need to be `Clone`. Common use cases: database connections, external API
/// clients, or any resource that requires async initialization or complex setup.
pub trait Provider: super::Injectable {}

pub struct ProviderAliasRegistrar {
    pub type_id: TypeId,
    pub register: fn(&ProviderRegistry, Arc<dyn Any + Send + Sync>),
}

inventory::collect!(ProviderAliasRegistrar);

pub struct ProviderRegistry {
    providers: RwMap<TypeId, AnyInjectable>,
}

impl ProviderRegistry {
    pub(crate) fn new() -> Self {
        Self {
            providers: RwMap::new(HashMap::new()),
        }
    }

    /// Registers a provider instance.
    ///
    /// Providers are instances that have already been constructed and are ready
    /// to be injected into other components. Typical use cases include database
    /// connections, HTTP clients, or external service configurations that cannot
    /// be auto-constructed from the State.
    pub fn register<T: super::Injectable>(&self, provider: T) {
        let type_id = TypeId::of::<T>();
        let instance: AnyInjectable = Arc::new(provider);

        self.providers.write().insert(type_id, instance.clone());

        for registrar in inventory::iter::<ProviderAliasRegistrar> {
            if registrar.type_id == type_id {
                (registrar.register)(self, instance.clone());
            }
        }
    }

    #[doc(hidden)]
    pub fn register_alias<T: super::Injectable + ?Sized>(&self, provider: Arc<T>) {
        let instance: AnyInjectable = Arc::new(provider);
        self.providers
            .write()
            .insert(TypeId::of::<Arc<T>>(), instance);
    }

    pub(crate) fn get_providers(&self) -> &RwMap<TypeId, AnyInjectable> {
        &self.providers
    }
}
