#![allow(clippy::missing_safety_doc)]

//! TheFlux Native Runtime (`fluxrt`) — 100% pure Rust implementation with full C ABI parity.

pub mod collections;
pub mod core;
pub mod ffi_alloc;
pub mod intrinsics;
pub mod io;
pub mod low;
pub mod low_ext;
pub mod mem;
pub mod strings;
pub mod sys;
