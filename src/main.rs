use clap::Parser;
use std::{
    sync::{Arc, Mutex},
    thread,
};
use tokio::sync::mpsc::{self};

use lib::{CANCEL_TOKEN, RingBuffer, args::Args, keyboard::KeyEvent, video::Window};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let args = Args::parse();
    let (width, height) = args.dimensions;
    if !args.palette.is_empty() && args.palette.len() != 16 {
        eprintln!(
            "Error: Palette must have exactly 16 colors, got {}",
            args.palette.len()
        );
        std::process::exit(1);
    }

    if args.keyboard && args.u64_address.is_none() {
        eprintln!("Error: --u64-address is required when --keyboard is set");
        std::process::exit(1);
    }

    let palette = (!args.palette.is_empty()).then_some(args.palette);

    let (audio_buffer, _stream) = if args.mute {
        (None, None)
    } else {
        let buffer = Arc::new(Mutex::new(RingBuffer::new(48_000, 12_000)));
        let stream = lib::init_audio(&buffer.clone());
        (Some(buffer), Some(stream))
    };

    // Create channel for video buffer updates
    let (video_tx, mut video_rx) = mpsc::channel::<Vec<u8>>(20);

    // Create channel for keyboard input, if keyboard passthrough is enabled
    let (keyboard_tx, keyboard_rx) = if args.keyboard {
        let (tx, rx) = mpsc::channel::<KeyEvent>(32);
        (Some(tx), Some(rx))
    } else {
        (None, None)
    };
    let u64_address = args.u64_address;
    let u64_password = args.u64_password;
    // Signalled once the keyboard task has released every key on the C64
    let (keyboard_done_tx, keyboard_done_rx) = std::sync::mpsc::channel::<()>();

    // Spawn concurrent tasks
    let network_config = lib::NetworkConfig {
        video_maddr: args.video_maddr,
        audio_maddr: args.audio_maddr,
        video_port: args.video_port,
        audio_port: args.audio_port,
    };
    thread::spawn(move || {
        let rt = match tokio::runtime::Runtime::new() {
            Ok(rt) => rt,
            Err(e) => {
                eprintln!("Failed to create tokio runtime: {e}");
                return;
            }
        };
        rt.block_on(async {
            if let (Some(rx), Some(address)) = (keyboard_rx, u64_address) {
                let client = lib::keyboard::InputClient::new(address, u64_password);
                tokio::spawn(async move {
                    lib::keyboard::run(client, rx).await;
                    let _ = keyboard_done_tx.send(());
                });
            }
            if let Err(e) = lib::network_tasks(network_config, video_tx, audio_buffer).await {
                eprintln!("Network task error: {e}");
            }
        });
    });

    lib::run_window(
        &Window { width, height },
        palette.as_deref(),
        &mut video_rx,
        keyboard_tx,
    )?;

    // The window is gone and its key sender with it; give the keyboard task
    // a moment to release held keys so none stay stuck down on the C64.
    if args.keyboard {
        let _ = keyboard_done_rx.recv_timeout(std::time::Duration::from_secs(3));
    }

    CANCEL_TOKEN.cancel();
    Ok(())
}
