//! One Rust library facade for the Rust.iq AI toolset.
//! Enable only the Cargo features your application needs.
pub mod core;
pub mod engine;
pub mod integrations;
pub mod components;
#[cfg(feature = "api")]
pub mod api;
#[cfg(feature = "api")]
pub mod chat;
pub use core::{Capability, capabilities};
pub use engine::{Component, ComponentKind, Engine, EngineError, Request, Response, Value};
