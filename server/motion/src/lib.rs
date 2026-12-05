//! Animation provider registry.
//!
//! Concrete providers live in their own crates. The host never imports a
//! provider implementation and never reads character package files.
use std::collections::BTreeMap;

pub use sim_contract::{MotionProviderFactory, ProviderRequest};

#[derive(Default)]
pub struct ProviderRegistry {
    factories: BTreeMap<String, Box<dyn MotionProviderFactory>>,
}

impl ProviderRegistry {
    pub fn register(&mut self, factory: Box<dyn MotionProviderFactory>) {
        self.factories.insert(factory.id().to_string(), factory);
    }

    pub fn factory(&self, id: &str) -> Option<&dyn MotionProviderFactory> {
        self.factories.get(id).map(Box::as_ref)
    }
}
