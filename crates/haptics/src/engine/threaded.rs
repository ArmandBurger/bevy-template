//! Threaded haptics engine for platforms that actually vibrate
//! (Android, iOS). Owns a dedicated `std::thread` holding the
//! platform-native state for its entire lifetime, drains and
//! coalesces bursts of patterns, and never blocks the Bevy frame.
//!
//! If the worker dies (init failure, spurious panic), `try_fire`
//! lazily respawns it — rate-limited to once per `RESPAWN_COOLDOWN`
//! so we don't churn threads on a device that genuinely has no
//! vibrator.
//!
//! The platform backend (Android JNI / iOS UIKit) is selected at
//! compile time via the `PlatformBackend` type alias below; the
//! engine itself only knows the backend's `new` / `fire` shape.

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::thread;
use std::time::{Duration, Instant};

use bevy::prelude::*;

use crate::HapticPattern;

#[cfg(target_os = "android")]
use crate::android::AndroidBackend as PlatformBackend;
#[cfg(target_os = "ios")]
use crate::ios::IosBackend as PlatformBackend;

pub const CHANNEL_CAPACITY: usize = 8;
const RESPAWN_COOLDOWN: Duration = Duration::from_secs(2);

/// Shared handle the Bevy dispatch system uses to enqueue patterns.
/// Cloning is cheap — only an `Arc` bump.
#[derive(Resource, Clone)]
pub struct HapticEngineHandle {
    state: Arc<Mutex<HandleState>>,
}

struct HandleState {
    sender: SyncSender<HapticPattern>,
    last_respawn_attempt: Option<Instant>,
}

impl HapticEngineHandle {
    /// Start the engine: open a bounded channel, spawn the worker
    /// thread that owns the JVM attachment, and return the handle the
    /// dispatch system clones into Bevy.
    pub fn start() -> Self {
        let (sender, receiver) = mpsc::sync_channel::<HapticPattern>(CHANNEL_CAPACITY);
        if let Err(error) = Self::spawn_worker_thread(receiver) {
            warn!("haptics: failed to spawn worker thread: {error}");
        }

        HapticEngineHandle {
            state: Arc::new(Mutex::new(HandleState {
                sender,
                last_respawn_attempt: None,
            })),
        }
    }

    /// Non-blocking enqueue. Drops the pattern with a debug log if the
    /// channel is full. If the worker has exited, respawns it (at most
    /// once per `RESPAWN_COOLDOWN`) and retries on the fresh channel.
    pub fn try_fire(&self, pattern: HapticPattern) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        match state.sender.try_send(pattern) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) => {
                debug!("haptics: channel full, dropping {pattern:?}");
            }
            Err(TrySendError::Disconnected(_)) => {
                Self::respawn_and_resend(&mut state, pattern);
            }
        }
    }

    /// Try to bring the engine back up after the worker thread has
    /// exited, then deliver the pattern that triggered the discovery.
    /// Skips silently while still inside `RESPAWN_COOLDOWN` so we
    /// don't churn threads on a device with no vibrator.
    fn respawn_and_resend(state: &mut HandleState, pattern: HapticPattern) {
        let now = Instant::now();
        let within_cooldown = state
            .last_respawn_attempt
            .is_some_and(|previous| now.duration_since(previous) < RESPAWN_COOLDOWN);
        if within_cooldown {
            return;
        }

        state.last_respawn_attempt = Some(now);
        debug!("haptics: worker gone, respawning");

        let (fresh_sender, receiver) = mpsc::sync_channel::<HapticPattern>(CHANNEL_CAPACITY);
        if let Err(error) = Self::spawn_worker_thread(receiver) {
            warn!("haptics: failed to respawn worker thread: {error}");
            return;
        }

        let _ = fresh_sender.try_send(pattern);
        state.sender = fresh_sender;
    }

    /// Spawn a named thread running the worker loop. Separated so both
    /// `start()` and the respawn path can share the spawn details.
    fn spawn_worker_thread(receiver: Receiver<HapticPattern>) -> std::io::Result<()> {
        thread::Builder::new()
            .name("haptics-engine".into())
            .spawn(move || Self::run_worker(receiver))
            .map(|_| ())
    }

    /// Long-running worker loop owning the platform backend. Blocks on
    /// the channel, coalesces bursts, and forwards the highest-priority
    /// pattern. Exits when the channel is closed or backend init fails.
    fn run_worker(receiver: Receiver<HapticPattern>) {
        let Some(mut backend) = Self::init_backend() else {
            return;
        };

        let mut buffer: Vec<HapticPattern> = Vec::with_capacity(CHANNEL_CAPACITY);
        while let Ok(first) = receiver.recv() {
            Self::drain_burst_into(&mut buffer, first, &receiver);
            backend.fire(HapticPattern::coalesce(&buffer));
        }

        debug!("haptics: channel closed, worker exiting");
    }

    /// Construct the platform backend, logging on failure. `None`
    /// means the worker should exit before entering its loop — there
    /// is no point pulling patterns off the channel with nowhere to
    /// send them.
    fn init_backend() -> Option<PlatformBackend> {
        match PlatformBackend::new() {
            Ok(backend) => {
                debug!("haptics: engine worker ready");
                Some(backend)
            }
            Err(error) => {
                warn!("haptics: backend init failed: {error}");
                None
            }
        }
    }

    /// Fill `buffer` with `first` plus everything else currently waiting
    /// on the channel without blocking. Caller passes the buffer
    /// pre-allocated to `CHANNEL_CAPACITY` so this never reallocates.
    fn drain_burst_into(
        buffer: &mut Vec<HapticPattern>,
        first: HapticPattern,
        receiver: &Receiver<HapticPattern>,
    ) {
        buffer.clear();
        buffer.push(first);

        while let Ok(next) = receiver.try_recv() {
            buffer.push(next);
        }
    }
}
