use std::collections::BTreeSet;

use minifb::{InputCallback, Key, KeyRepeat, WindowOptions};
use tokio::sync::mpsc::{Receiver, Sender};
use tracing::{debug, warn};

use crate::constants::{COLORS, HEIGHT, WIDTH, colors_to_u32};
use crate::keyboard::{C64Key, KeyEvent, desired_held, from_char, handled_by_matrix};

pub struct Window {
    pub width: usize,
    pub height: usize,
}

/// Queues `event` without blocking the render thread; a full queue means
/// the device is not keeping up, so the event is dropped.
fn send_key(tx: &Sender<KeyEvent>, event: KeyEvent) {
    if tx.try_send(event).is_err() {
        warn!("Keyboard queue full or closed, dropping {event:?}");
    }
}

/// Types digits and punctuation as taps. Letters, space and control keys
/// are held on the matrix by the polling in [`run_window`] instead.
struct KeyboardInput {
    tx: Sender<KeyEvent>,
}

impl InputCallback for KeyboardInput {
    fn add_char(&mut self, uni_char: u32) {
        let Some(c) = char::from_u32(uni_char) else {
            return;
        };
        if handled_by_matrix(c) {
            return;
        }
        if let Some(keys) = from_char(c) {
            send_key(&self.tx, KeyEvent::Tap(keys));
        } else {
            debug!("No C64 key for {c:?}");
        }
    }
}

/// Sends the presses and releases that turn `held` into `now`.
fn sync_held(tx: &Sender<KeyEvent>, held: &mut BTreeSet<C64Key>, now: BTreeSet<C64Key>) {
    for &key in held.difference(&now) {
        send_key(tx, KeyEvent::Release(key));
    }
    for &key in now.difference(held) {
        send_key(tx, KeyEvent::Press(key));
    }
    *held = now;
}

/// # Panics
/// Panics if there are conversion errors
/// # Errors
/// Returns an error if unable to open the window
pub fn run_window(
    win_config: &Window,
    palette: Option<&[u32]>,
    video_rx: &mut Receiver<Vec<u8>>,
    keyboard_tx: Option<Sender<KeyEvent>>,
) -> Result<(), String> {
    let mut window = minifb::Window::new(
        "U64 Viewer - ESC to exit",
        win_config.width,
        win_config.height,
        WindowOptions {
            resize: true,
            scale_mode: minifb::ScaleMode::AspectRatioStretch,
            ..Default::default()
        },
    )
    .map_err(|e| format!("ERROR: {e}"))?;

    let keyboard_tx = keyboard_tx.inspect(|tx| {
        window.set_input_callback(Box::new(KeyboardInput { tx: tx.clone() }));
    });

    let mut frame = vec![0u32; WIDTH * HEIGHT].into_boxed_slice();
    let colors: [[u8; 4]; 16] = if let Some(palette) = palette
        && !palette.is_empty()
    {
        let mut result = [[0u8; 4]; 16];
        for (i, &color) in palette.iter().enumerate() {
            // Extract RGB from hex color (assuming format 0xRRGGBB)
            let r = u8::try_from((color >> 16) & 0xFF).expect("conversion error");
            let g = u8::try_from((color >> 8) & 0xFF).expect("conversion error");
            let b = u8::try_from(color & 0xFF).expect("conversion error");
            result[i] = [0, r, g, b]; // ARGB format with alpha = 0
        }
        result
    } else {
        COLORS
    };

    let mut held = BTreeSet::new();
    while window.is_open() && !window.is_key_down(Key::Escape) {
        if let Some(tx) = &keyboard_tx {
            sync_held(tx, &mut held, desired_held(&window.get_keys()));
            if window.is_key_pressed(Key::PageUp, KeyRepeat::No) {
                send_key(tx, KeyEvent::Restore);
            }
        }
        while let Ok(video_buffer) = video_rx.try_recv() {
            let mut pos = 0;
            for y_pos in 0..video_buffer.len() {
                for x_pos in 0..192 {
                    if pos >= video_buffer.len() {
                        break;
                    }
                    let byte = video_buffer[pos] as usize;
                    let frame_pos = (y_pos * WIDTH) + 2 * x_pos;
                    if frame_pos >= frame.len() {
                        continue;
                    }
                    frame[frame_pos] = colors_to_u32(colors[byte & 0x0f]);
                    frame[frame_pos + 1] = colors_to_u32(colors[byte >> 4]);
                    pos += 1;
                }
            }
        }
        _ = window.update_with_buffer(&frame, WIDTH, HEIGHT);
        // TODO: Do we really need this sleep?
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
    if let Some(tx) = &keyboard_tx {
        send_key(tx, KeyEvent::ReleaseAll);
    }
    Ok(())
}
