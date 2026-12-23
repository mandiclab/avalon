//! Prints what the controllers do, for a while: `cargo run -p avalon-pads --example pads -- 20`.

use std::{
    env, thread,
    time::{Duration, Instant},
};

use avalon_pads::Pads;

fn main() {
    let seconds = env::args()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(10);
    let mut pads = Pads::start().expect("SDL");
    let began = Instant::now();
    let mut before = Vec::new();
    while began.elapsed() < Duration::from_secs(seconds) {
        let changed = pads.read();
        if changed {
            println!("{} connected", pads.all().len());
        }
        let now: Vec<_> = pads
            .all()
            .iter()
            .map(|pad| (pad.id, pad.state, pad.battery))
            .collect();
        if now != before {
            for pad in pads.all() {
                println!(
                    "{} {} {:?} {:?} {:?}",
                    pad.id, pad.name, pad.family, pad.battery, pad.state
                );
            }
            before = now;
        }
        thread::sleep(Duration::from_millis(4));
    }
}
