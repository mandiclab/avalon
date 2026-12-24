//! Plays songs one after another, for some seconds, on this computer's output:
//! `cargo run --example play -- <seconds> <volume> <song>...`

use std::{thread, time::Duration};

use avalon_audio::{
    engine::{Cue, Engine, Order},
    output,
};

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = || args.next().and_then(|it| it.parse::<f64>().ok());
    let (Some(seconds), Some(volume)) = (number(), number()) else {
        return eprintln!("play <seconds> <volume> <song>...");
    };
    let engine = Engine::new(output::of_this_computer(), |told| println!("{told:?}"));
    engine.order(Order::Volume {
        level: volume as f32,
    });
    for (key, file) in (0..).zip(args) {
        let song = Cue {
            key,
            file: file.into(),
        };
        engine.order(match key {
            0 => Order::Play { song, at: 0.0 },
            _ => Order::Next { song: Some(song) },
        });
    }
    thread::sleep(Duration::from_secs_f64(seconds));
}
