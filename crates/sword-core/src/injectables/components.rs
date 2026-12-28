use std::{
    any::{TypeId, type_name},
    collections::HashMap,
    sync::Arc,
};

use super::AnyInjectable;
use crate::diagnostic::SourceLocation;
use crate::{DependencyInjectionError, HasDeps, RwMap, State};

type ComponentBuilderFn = Box<dyn Fn(&State) -> Result<AnyInjectable, DependencyInjectionError>>;

/// Trait for injectable components that can be automatically constructed
/// by the dependency container with automatic dependency resolution.
///
/// Components are services or dependencies that need to be built from other
/// components in the State.
///
/// Use the `#[injectable]` macro to automatically implement this trait.
pub trait Component: HasDeps + super::Injectable {
    /// Returns where the component was declared, when the `#[injectable]` macro
    /// could capture it.
    fn source_location() -> Option<SourceLocation> {
        None
    }

    /// Returns the interface keys this component is registered under.
    fn aliases() -> Vec<TypeId> {
        Vec::new()
    }

    /// Registers interface aliases for a newly built component.
    fn register_aliases(_this: Arc<Self>, _state: &State) {}
}

pub struct ComponentRegistry {
    builders: RwMap<TypeId, ComponentBuilderFn>,
    dependency_graph: RwMap<TypeId, Vec<TypeId>>,
}

impl ComponentRegistry {
    pub(crate) fn new() -> Self {
        Self {
            builders: RwMap::new(HashMap::new()),
            dependency_graph: RwMap::new(HashMap::new()),
        }
    }

    /// Registers a struct that implements `Component`.
    ///
    /// `Component` structs can be built automatically from other components and
    /// providers, without a manual constructor.
    pub fn register<T: Component>(&self) {
        let type_id = TypeId::of::<T>();
        let type_name = type_name::<T>();
        let location = T::source_location();

        for alias in T::aliases() {
            self.dependency_graph.write().insert(alias, vec![type_id]);
        }

        let component_builder = Box::new(move |state: &State| {
            let instance = Arc::new(
                T::build(state)
                    .map_err(|e| DependencyInjectionError::build_failed(type_name, e, location))?,
            );

            T::register_aliases(Arc::clone(&instance), state);

            Ok(instance as AnyInjectable)
        });

        self.dependency_graph.write().insert(type_id, T::deps());
        self.builders.write().insert(type_id, component_builder);
    }

    pub(crate) fn get_builders(&self) -> &RwMap<TypeId, ComponentBuilderFn> {
        &self.builders
    }

    pub(crate) fn get_dependency_graph(&self) -> &RwMap<TypeId, Vec<TypeId>> {
        &self.dependency_graph
    }
}
