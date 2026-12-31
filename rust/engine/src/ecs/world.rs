//! ECS world for Pixel Rift engine.
//! Minimal entity-component-storage using hecs.

use hecs::{Entity, World as HecsWorld};

/// Wrapper around hecs::World providing typed access.
pub struct World {
    inner: HecsWorld,
}

impl World {
    pub fn new() -> Self {
        Self {
            inner: HecsWorld::new(),
        }
    }

    pub fn spawn<T: hecs::Bundle>(&mut self, bundle: T) -> Entity {
        self.inner.spawn(bundle)
    }

    pub fn get<T: hecs::Component>(&self, entity: Entity) -> Option<hecs::Ref<'_, T>> {
        self.inner.get::<&T>(entity).ok()
    }

    pub fn query_mut<Q: hecs::Query>(&mut self) -> hecs::QueryMut<'_, Q> {
        self.inner.query_mut()
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}
