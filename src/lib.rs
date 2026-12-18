//! One Rust library facade for the Rust.iq AI toolset.
//! Enable only the Cargo features your application needs.
#[cfg(feature = "api")]
pub mod api;
#[cfg(feature = "api")]
pub mod chat;
pub mod components;
pub mod core;
pub mod engine;
pub mod integrations;
pub use core::{Capability, capabilities};
pub use engine::{
    AsyncComponent, Component, ComponentKind, Engine, EngineError, Request, Response, Value,
};
