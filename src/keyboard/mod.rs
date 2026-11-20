mod client;
mod keys;

use std::collections::BTreeSet;

use tokio::sync::mpsc::Receiver;
use tracing::warn;

pub use client::{InputBatch, InputClient, InputError, InputEvent, Transition};
pub use keys::{C64Key, desired_held, from_char, handled_by_matrix, host_key};

/// Most key events merged into one request. Each produces at most three API
/// events, which keeps a batch well under the API's 64-event and 4 KB limits.
const MAX_EVENTS_PER_BATCH: usize = 16;

/// A key event captured from the window, destined for the C64 keyboard
/// matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEvent {
    /// Hold a key down until it is released.
    Press(C64Key),
    /// Let go of a held key.
    Release(C64Key),
    /// Press and release a key combination to type one character.
    Tap(&'static [C64Key]),
    /// Tap RESTORE (wired to NMI, so it can only be tapped).
    Restore,
    /// Let go of everything.
    ReleaseAll,
}

fn keyboard(transition: Transition, inputs: Vec<C64Key>) -> InputEvent {
    InputEvent::Keyboard { transition, inputs }
}

/// Turns key events into API events, keeping `held` up to date with what is
/// held on the matrix.
///
/// A tap made while shift is held would reach the C64 shifted, so held
/// shift keys are released around it and pressed again afterwards.
pub fn build_batch(
    held: &mut BTreeSet<C64Key>,
    events: impl IntoIterator<Item = KeyEvent>,
) -> Vec<InputEvent> {
    let mut out = Vec::new();
    for event in events {
        match event {
            KeyEvent::Press(key) => {
                if held.insert(key) {
                    out.push(keyboard(Transition::Press, vec![key]));
                }
            }
            KeyEvent::Release(key) => {
                if held.remove(&key) {
                    out.push(keyboard(Transition::Release, vec![key]));
                }
            }
            KeyEvent::Tap(keys) => {
                let shifts: Vec<C64Key> = held.iter().copied().filter(|k| k.is_shift()).collect();
                if !shifts.is_empty() {
                    out.push(keyboard(Transition::Release, shifts.clone()));
                }
                out.push(keyboard(Transition::Tap, keys.to_vec()));
                if !shifts.is_empty() {
                    out.push(keyboard(Transition::Press, shifts));
                }
            }
            KeyEvent::Restore => out.push(keyboard(Transition::Tap, vec![C64Key::Restore])),
            KeyEvent::ReleaseAll => {
                held.clear();
                out.push(InputEvent::ReleaseAll);
            }
        }
    }
    out
}

/// Feeds events received on `rx` to the C64 over HTTP until every sender is
/// dropped, then releases every key this API holds.
pub async fn run(client: InputClient, mut rx: Receiver<KeyEvent>) {
    let mut held = BTreeSet::new();
    let mut pending = Vec::with_capacity(MAX_EVENTS_PER_BATCH);
    while rx.recv_many(&mut pending, MAX_EVENTS_PER_BATCH).await > 0 {
        let events = build_batch(&mut held, pending.drain(..));
        if events.is_empty() {
            continue;
        }
        if let Err(e) = client.apply(&events).await {
            warn!("Failed to send keys to C64U: {e}");
        }
    }
    if let Err(e) = client.apply(&[InputEvent::ReleaseAll]).await {
        warn!("Failed to release keys on C64U: {e}");
    }
}
