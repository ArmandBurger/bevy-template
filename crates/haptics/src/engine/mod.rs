//! Engine implementation chosen at compile time from the target
//! platform's haptics capability:
//!
//! - **Android, iOS**: [`threaded`] — owns a dedicated worker thread,
//!   coalesces bursts through a bounded channel, and dispatches them
//!   to a platform-specific backend that holds JVM/UIKit state.
//! - **Linux, Windows, macOS**: [`noop`] — zero-sized type. No thread,
//!   no channel, no allocations; method calls compile to nothing.
//!
//! Both implementations expose the same surface (`start`, `try_fire`)
//! so the plugin and dispatch system stay platform-agnostic.

#[cfg(any(target_os = "android", target_os = "ios"))]
mod threaded;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod noop;

#[cfg(any(target_os = "android", target_os = "ios"))]
pub use threaded::HapticEngineHandle;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub use noop::HapticEngineHandle;
